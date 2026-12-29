// SPDX-License-Identifier: Apache-2.0
//! Compiled only in the local simulator suite. No endpoint or terminal
//! credential can be supplied to an installed service by this module.
use super::{
    AtomicBool, AuthorizeRequest, DEVICE_WINDOW, Duration, Failure, Instant, JournalError,
    ReadbackOutcome, Report, State, loopback, now, require_window,
};
use crate::operator_connection::review_channel::device_before::device_review::{
    RecordedDevice, RehearsalParts,
};
use serde_json::json;
use sha2::Digest;

fn input_limit(started: Instant, deadline: Instant) -> Result<Instant, Failure> {
    let left = deadline.saturating_duration_since(started);
    require_window(left, DEVICE_WINDOW)?;
    started
        .checked_add((left - DEVICE_WINDOW).min(Duration::from_secs(30)))
        .ok_or(Failure::Budget)
}

impl RecordedDevice<'_> {
    // No caller-selected peer, journal, plan, clock or cancellation flag.
    // The fixture can decline to supply its one synthetic input.
    pub(crate) fn rehearse_for_fixture(
        self,
        input: impl FnOnce(Instant, &AtomicBool) -> Option<AuthorizeRequest>,
    ) -> Report {
        let mut trial = self.into_rehearsal_parts();
        let mut report = Report {
            result: Err(Failure::Route),
            sessions: Default::default(),
            quarantine: false,
        };
        let key = match trial.input_once(input) {
            Ok(key) => key,
            Err(error) => {
                report.result = Err(error);
                if let Err(error) = trial.journal.refuse_device_review(trial.wall.as_secs()) {
                    report.result = Err(error.into());
                    report.quarantine = true;
                }
                return report;
            }
        };
        let result = trial.journal.drive(
            &trial.reviewed,
            trial.cancellation.flag(),
            key,
            &mut report,
            trial.peer,
            trial.wall,
        );
        report.result = result.map(|last_wall| {
            trial.wall = last_wall;
            ReadbackOutcome::MatchingAfter
        });
        if report.sessions.iter().any(|session| {
            session.gateway_close == Some(false) || session.device_close == Some(false)
        }) {
            report.quarantine = true;
        }
        if let Err(error) = trial.file(&mut report) {
            report.result = Err(error);
            report.quarantine = true;
        }
        report
    }
}

impl RehearsalParts<'_> {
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
        if !loopback(self.peer)
            || !self.journal.device_replacement
            || !self.journal.gateway.ip().is_private()
            || self.journal.gateway.port() != 3671
            || self.journal.target.secure_required
        {
            return Err(Failure::Route);
        }
        self.journal.expires = self.journal.expires.min(self.expires);
        self.journal.deadline = self.journal.deadline.min(self.deadline);
        self.check_time()?;
        self.journal
            .bind_device_review(self.wall.as_secs(), self.journal.deadline)?;
        self.check_time()?;
        input_limit(Instant::now(), self.journal.deadline)
    }

    fn input_once(
        &mut self,
        input: impl FnOnce(Instant, &AtomicBool) -> Option<AuthorizeRequest>,
    ) -> Result<AuthorizeRequest, Failure> {
        let limit = self.before_contact()?;
        let key = input(limit, self.cancellation.flag()).ok_or(Failure::Authorization)?;
        self.before_contact()?;
        if Instant::now() >= limit {
            return Err(Failure::Budget);
        }
        Ok(key)
    }

    fn check_comparison(&mut self, report: &Report) -> Result<(), Failure> {
        if self.journal.state != State::PostconditionsPending || self.journal.index != 53 {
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
    // the final sync. No separate writer receipt exists in this rehearsal.
    fn file(&mut self, report: &mut Report) -> Result<(), Failure> {
        if report.result.is_ok()
            && let Err(error) = self.check_comparison(report)
        {
            report.result = Err(error);
            report.quarantine = true;
        }
        let binding = self.journal.binding.as_ref().ok_or(Failure::Selection)?;
        let prefix = self.journal.journal_hash.clone().finalize();
        let hex = |bytes: &[u8]| {
            bytes
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        self.journal.persist(json!({
            "kind": "device_rehearsal_terminal.v1",
            "plan_sha256": self.journal.plan_sha256,
            "observed_gateway": self.peer,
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
        }))?;
        if report.result.is_ok() {
            if self.journal.expire_after_terminal {
                self.journal.deadline = Instant::now();
            }
            if let Err(error) = self.check_comparison(report) {
                self.journal
                    .persist(json!({
                        "kind": "device_rehearsal_filing_refusal.v1",
                        "proposal_sha256": self.journal.proposal_sha256,
                        "at_utc_seconds": now(),
                        "result": error.key(),
                        "quarantine": true,
                        "physical_success": false,
                    }))
                    .map_err(|_| Failure::Journal(JournalError::Persistence))?;
                return Err(error);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_reserves_the_complete_device_window_and_never_extends_it() {
        let start = Instant::now();
        let edge = start + DEVICE_WINDOW;
        assert_eq!(DEVICE_WINDOW, Duration::from_secs(96));
        assert_eq!(input_limit(start, start), Err(Failure::Budget));
        assert_eq!(input_limit(start, edge), Err(Failure::Budget));
        assert_eq!(
            input_limit(start, edge + Duration::from_nanos(1)),
            Ok(start + Duration::from_nanos(1))
        );
        assert_eq!(
            input_limit(start, start + Duration::from_secs(120)),
            Ok(start + Duration::from_secs(24))
        );
        assert_eq!(
            input_limit(start, start + Duration::from_secs(300)),
            Ok(start + Duration::from_secs(30))
        );
    }
}
