// SPDX-License-Identifier: Apache-2.0
//! Consume the only handoff from a recorded device review. The test
//! build has a local peer and an injected credential, the foreground
//! library has the original protected route and terminal only.
#[cfg(test)]
use super::AtomicBool;
use super::{
    AuthorizeRequest, Duration, Failure, Instant, JournalError, ReadbackOutcome, Report, Schedule,
    State, now, require_window,
};
use crate::operator_connection::review_channel::device_before::device_review::{
    DispatchParts, RecordedDevice,
};
use serde_json::json;
use sha2::Digest;

#[cfg(test)]
const REFUSAL: &str = "device_rehearsal_filing_refusal.v1";
#[cfg(not(test))]
const REFUSAL: &str = "device_writer_filing_refusal.v1";

// The route is already sealed by the continuous Before. This helper
// formats additional evidence only. It cannot open a session.
fn mark_foreground(record: &mut serde_json::Value, elapsed: Duration) -> Result<(), Failure> {
    let schedule = Schedule::for_locked_before(elapsed)?;
    let nanos = u64::try_from(elapsed.as_nanos()).map_err(|_| Failure::Budget)?;
    record["kind"] = json!("device_writer_terminal.v1");
    record["locked_before_ns"] = json!(nanos);
    record["dispatch_reserve_seconds"] = json!(schedule.dispatch.as_secs());
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn input_limit(
    started: Instant,
    deadline: Instant,
    schedule: Schedule,
) -> Result<Instant, Failure> {
    let left = deadline.saturating_duration_since(started);
    require_window(left, schedule.dispatch)?;
    started
        .checked_add((left - schedule.dispatch).min(Duration::from_secs(30)))
        .ok_or(Failure::Budget)
}

/// Only the writer can create this value. Keep the verified copy after
/// releasing the lease without ever reopening the journal by pathname.
#[derive(PartialEq, Eq)]
pub(crate) struct ClosedJournal {
    bytes: Vec<u8>,
    digest: String,
    pub(crate) last_wall: Duration,
    pub(crate) expires: u64,
}

impl std::fmt::Debug for ClosedJournal {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.debug_struct("ClosedJournal").finish_non_exhaustive()
    }
}

impl ClosedJournal {
    pub(crate) fn digest(&self) -> &str {
        &self.digest
    }
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl RecordedDevice<'_> {
    #[cfg(test)]
    pub(crate) fn rehearse_for_fixture(
        self,
        input: impl FnOnce(Instant, &AtomicBool) -> Option<AuthorizeRequest>,
    ) -> Report {
        self.dispatch(input).0
    }

    pub(crate) fn dispatch(
        self,
        #[cfg(test)] input: impl FnOnce(Instant, &AtomicBool) -> Option<AuthorizeRequest>,
    ) -> (Report, Option<ClosedJournal>) {
        let mut operation = self.into_dispatch_parts();
        // Preserve the original issuance/proposal cap for delivery only.
        // Device work narrows the journal further before first contact.
        let issued_expiry = operation.journal.expires;
        let mut report = Report {
            result: Err(Failure::Route),
            sessions: Default::default(),
            quarantine: false,
        };
        let key = match operation.input_once(
            #[cfg(test)]
            input,
        ) {
            Ok(key) => key,
            Err(error) => {
                report.result = Err(error);
                if let Err(error) = operation
                    .journal
                    .refuse_device_review(operation.wall.as_secs())
                {
                    report.result = Err(error.into());
                    report.quarantine = true;
                }
                return (report, None);
            }
        };
        let result = operation.journal.drive(
            &operation.reviewed,
            operation.cancellation.flag(),
            key,
            &mut report,
            Some(operation.route),
            operation.wall,
        );
        report.result = result.map(|last_wall| {
            operation.wall = last_wall;
            ReadbackOutcome::MatchingAfter
        });
        if report.sessions.iter().any(|session| {
            session.gateway_close == Some(false) || session.device_close == Some(false)
        }) {
            report.quarantine = true;
        }
        let closed = match operation.file(&mut report, issued_expiry) {
            Ok(closed) => closed,
            Err(error) => {
                report.result = Err(error);
                report.quarantine = true;
                None
            }
        };
        (report, closed)
    }
}

impl DispatchParts<'_> {
    // Preserve the earlier end of either clock, including a deadline
    // shortened between issuing the challenge and delivering the receipt.
    fn check_time(&mut self) -> Result<(), Failure> {
        let sampled = Instant::now();
        let wall = self
            .journal
            .filing_time(self.wall, self.cancellation.flag())?;
        let left = Duration::from_secs(self.journal.expires)
            .checked_sub(wall)
            .ok_or(Failure::Expired)?;
        let limit = sampled.checked_add(left).ok_or(Failure::Expired)?;
        self.journal.deadline = self.journal.deadline.min(limit);
        self.wall = wall;
        if Instant::now() >= self.journal.deadline {
            return Err(Failure::Expired);
        }
        Ok(())
    }

    fn before_contact(&mut self) -> Result<Instant, Failure> {
        if !self.journal.device_replacement {
            return Err(Failure::Route);
        }
        self.route
            .destination(self.journal.gateway, self.journal.target)?;
        self.journal.expires = self.journal.expires.min(self.expires);
        self.journal.deadline = self.journal.deadline.min(self.deadline);
        self.check_time()?;
        self.journal
            .bind_device_review(self.wall.as_secs(), self.journal.deadline)?;
        self.check_time()?;
        input_limit(
            Instant::now(),
            self.journal.deadline,
            self.route.schedule()?,
        )
    }

    fn input_once(
        &mut self,
        #[cfg(test)] input: impl FnOnce(Instant, &AtomicBool) -> Option<AuthorizeRequest>,
    ) -> Result<AuthorizeRequest, Failure> {
        let limit = self.before_contact()?;
        #[cfg(test)]
        let supplied = input(limit, self.cancellation.flag());
        #[cfg(not(test))]
        let supplied = self.route.input(limit, self.cancellation.flag());
        let key = supplied.ok_or(Failure::Authorization)?;
        self.before_contact()?;
        if Instant::now() >= limit {
            return Err(Failure::Budget);
        }
        Ok(key)
    }

    fn check_comparison(&mut self, report: &Report) -> Result<(), Failure> {
        if report.result != Ok(ReadbackOutcome::MatchingAfter)
            || !report.quarantine
            || self.journal.state != State::PostconditionsPending
            || self.journal.index != 53
        {
            return Err(Failure::Selection);
        }
        if report.sessions.iter().any(|session| {
            session.gateway_close != Some(true) || session.device_close != Some(true)
        }) {
            return Err(Failure::Cleanup);
        }
        self.check_time()?;
        self.journal.check_binding(self.wall.as_secs())?;
        self.check_time()
    }

    // Use the existing checked journal so the same held descriptors,
    // file digests and two-entry directory remain authoritative through
    // the final sync. There is no separately writable success receipt.
    fn snapshot_closed(
        &mut self,
        report: &Report,
        issued_expiry: u64,
    ) -> Result<ClosedJournal, Failure> {
        self.check_comparison(report)?;
        let digest: [u8; 32] = self.journal.journal_hash.clone().finalize().into();
        let bytes = self
            .journal
            .binding
            .as_ref()
            .ok_or(Failure::Selection)?
            .checked_journal(&self.journal.file, self.journal.bytes, digest)
            .map_err(JournalError::Review)?;
        self.check_comparison(report)?;
        Ok(ClosedJournal {
            bytes,
            digest: hex(&digest),
            last_wall: self.wall,
            expires: issued_expiry,
        })
    }

    fn file(
        &mut self,
        report: &mut Report,
        issued_expiry: u64,
    ) -> Result<Option<ClosedJournal>, Failure> {
        if report.result.is_ok()
            && let Err(error) = self.check_comparison(report)
        {
            report.result = Err(error);
            report.quarantine = true;
        }
        let binding = self.journal.binding.as_ref().ok_or(Failure::Selection)?;
        let prefix = self.journal.journal_hash.clone().finalize();
        let peer = self
            .route
            .destination(self.journal.gateway, self.journal.target)?;
        let mut record = json!({
            "plan_sha256": self.journal.plan_sha256,
            "observed_gateway": peer,
            "assertion_sha256": hex(binding.assertion_sha256()),
            "journal_prefix_sha256": hex(&prefix),
            "proposal_sha256": self.journal.proposal_sha256,
            "at_utc_seconds": now(),
            "index": self.journal.index,
            "result": report.result.as_ref().map_or_else(Failure::key, |_| "matching_after"),
            "sessions": report.sessions,
            "quarantine": report.quarantine,
            "physical_success": false,
            "functional_effect": "not_tested",
        });
        #[cfg(not(test))]
        mark_foreground(&mut record, self.route.before_duration())?;
        #[cfg(test)]
        {
            record["kind"] = json!("device_rehearsal_terminal.v1");
        }
        self.journal.persist(record)?;
        if report.result.is_ok() {
            #[cfg(test)]
            if self.journal.expire_after_terminal {
                self.journal.deadline = Instant::now();
            }
            let error = match self.snapshot_closed(report, issued_expiry) {
                Ok(closed) => return Ok(Some(closed)),
                Err(error) => error,
            };
            self.journal
                .persist(json!({
                    "kind": REFUSAL,
                    "proposal_sha256": self.journal.proposal_sha256,
                    "at_utc_seconds": now(),
                    "result": error.key(),
                    "quarantine": true,
                    "physical_success": false,
                }))
                .map_err(|_| Failure::Journal(JournalError::Persistence))?;
            return Err(error);
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_dispatch_foreground_evidence_keeps_the_unrounded_observation() {
        let mut record = json!({"physical_success":false});
        assert_eq!(
            mark_foreground(&mut record, Duration::ZERO),
            Err(Failure::Budget)
        );
        assert_eq!(record, json!({"physical_success":false}));
        mark_foreground(&mut record, Duration::from_nanos(13_000_000_001)).unwrap();
        assert_eq!(
            record,
            json!({
                "kind":"device_writer_terminal.v1","locked_before_ns":13_000_000_001_u64,
                "dispatch_reserve_seconds":99,"physical_success":false
            })
        );
    }

    #[test]
    fn input_reserves_the_complete_device_window_and_never_extends_it() {
        let start = Instant::now();
        let schedule = Schedule::for_locked_before(Duration::from_millis(12_533)).unwrap();
        let edge = start + schedule.dispatch;
        assert_eq!(schedule.dispatch, Duration::from_secs(96));
        assert_eq!(input_limit(start, start, schedule), Err(Failure::Budget));
        assert_eq!(input_limit(start, edge, schedule), Err(Failure::Budget));
        assert_eq!(
            input_limit(start, edge + Duration::from_nanos(1), schedule),
            Ok(start + Duration::from_nanos(1))
        );
        assert_eq!(
            input_limit(start, start + Duration::from_secs(120), schedule),
            Ok(start + Duration::from_secs(24))
        );
        assert_eq!(
            input_limit(start, start + Duration::from_secs(200), schedule),
            Ok(start + Duration::from_secs(30))
        );
        assert_eq!(
            input_limit(start, start + Duration::from_secs(300), schedule),
            Ok(start + Duration::from_secs(30))
        );
    }
}
