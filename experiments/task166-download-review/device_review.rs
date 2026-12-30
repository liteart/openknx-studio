// SPDX-License-Identifier: Apache-2.0
//! One selected device ceremony on an existing operator connection.
use super::{Cancellation, DeviceReview, DeviceRoute, Error, HandlerFailure, Reviewed, Waiting};
use crate::{
    operator_connection::{MAX_FRAME, MAX_REPLY, review_channel::Recording},
    root_passkey::replacement::step_journal::StepJournal,
};
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// A single-use handoff with a borrow of the exact retained plan.
/// No file, serialized receipt or client credential can construct it.
pub(crate) struct RecordedDevice<'a> {
    route: &'a DeviceRoute,
    journal: StepJournal<'a>,
    reviewed: Reviewed<'a>,
    clock: Window,
}

// The one-use dispatcher receives the original route and recorded journal together.
pub(crate) struct DispatchParts<'a> {
    pub(crate) journal: StepJournal<'a>,
    pub(crate) reviewed: Reviewed<'a>,
    pub(crate) route: &'a DeviceRoute,
    pub(crate) cancellation: Cancellation,
    pub(crate) deadline: Instant,
    pub(crate) expires: u64,
    pub(crate) wall: Duration,
}

impl<'a> RecordedDevice<'a> {
    pub(crate) fn into_dispatch_parts(self) -> DispatchParts<'a> {
        DispatchParts {
            journal: self.journal,
            reviewed: self.reviewed,
            route: self.route,
            cancellation: self.clock.cancellation,
            deadline: self.clock.deadline,
            expires: self.clock.expires,
            wall: self.clock.wall,
        }
    }
}

#[cfg(test)]
impl RecordedDevice<'_> {
    pub(crate) fn shorten_after_unload_for_fixture(&mut self) {
        self.journal
            .shorten_after_unload_intent_for_fixture(Duration::from_secs(75));
    }

    pub(crate) fn expire_at_filing_for_fixture(&mut self) {
        self.journal.expire_after_terminal = true;
    }

    pub(crate) fn proposal_sha256(&self) -> &str {
        self.journal.review_digest_for_fixture()
    }
}

struct Window {
    cancellation: Cancellation,
    deadline: Instant,
    expires: u64,
    wall: Duration,
}

impl Window {
    fn observe(&mut self, sampled: Instant, wall: Duration) -> Result<u64, HandlerFailure> {
        if self.cancellation.cancelled() {
            return Err(HandlerFailure::Cancelled);
        }
        if wall < self.wall || sampled >= self.deadline {
            return Err(HandlerFailure::Deadline);
        }
        let left = Duration::from_secs(self.expires)
            .checked_sub(wall)
            .filter(|left| !left.is_zero())
            .ok_or(HandlerFailure::Deadline)?;
        self.deadline = self
            .deadline
            .min(sampled.checked_add(left).ok_or(HandlerFailure::Deadline)?);
        self.wall = wall;
        Ok(wall.as_secs())
    }

    fn check(&mut self) -> Result<u64, HandlerFailure> {
        // Sample monotonic time first to avoid granting extra time during
        // wall-clock conversion. Neither clock can renew the other.
        let sampled = Instant::now();
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| HandlerFailure::Deadline)?;
        let now = self.observe(sampled, wall)?;
        if Instant::now() >= self.deadline {
            return Err(HandlerFailure::Deadline);
        }
        Ok(now)
    }

    fn reserve(&mut self, required: Duration) -> Result<(), HandlerFailure> {
        self.check()?;
        if self.deadline.saturating_duration_since(Instant::now()) <= required {
            return Err(HandlerFailure::Deadline);
        }
        Ok(())
    }

    // The review and input must fit before the reserved execution work.
    // Keep the original full window for the journal and future device steps.
    fn submission_window(
        &mut self,
        required: Duration,
        authentication: (Instant, u64),
    ) -> Result<Self, HandlerFailure> {
        self.check()?;
        let deadline = self
            .deadline
            .checked_sub(required)
            .ok_or(HandlerFailure::Deadline)?
            .min(authentication.0);
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or(HandlerFailure::Deadline)?;
        let expires = self
            .wall
            .checked_add(remaining)
            .ok_or(HandlerFailure::Deadline)?
            .as_secs()
            .min(self.expires)
            .min(authentication.1);
        let mut review = Self {
            cancellation: self.cancellation.clone(),
            deadline,
            expires,
            wall: self.wall,
        };
        // The browser displays an exclusive whole second. Reject subsecond
        // remainders that cannot be displayed as a future UTC timestamp.
        review.check()?;
        Ok(review)
    }

    fn review_body(&self, ready: &[u8]) -> Result<Vec<u8>, HandlerFailure> {
        // This is the broker's bounded reply, never an operator submission.
        // Only narrow its display time. Do not rewrite the proposal, digest,
        // challenge options or the authority stored for later execution.
        let invalid = || HandlerFailure::Operator(Error::InvalidFrame);
        let mut page: serde_json::Value =
            crate::operator_connection::unique_json(ready).map_err(|_| invalid())?;
        if page["schema"] != 2
            || page["status"] != "device_replacement_ready"
            || page["physical_authorization"] != false
            || page["expires_at_utc_seconds"]
                .as_u64()
                .is_none_or(|at| self.expires > at)
        {
            return Err(invalid());
        }
        page["expires_at_utc_seconds"] = self.expires.into();
        serde_json::to_vec(&page).map_err(|_| invalid())
    }

    // Short bounded waits allow a cancelled partial prefix, body or final
    // half-close to be abandoned even if the other endpoint remains open.
    fn transfer(
        &mut self,
        mut attempt: impl FnMut(Duration) -> io::Result<usize>,
    ) -> Result<usize, HandlerFailure> {
        loop {
            self.check()?;
            let left = self
                .deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
                .ok_or(HandlerFailure::Deadline)?;
            match attempt(left.min(Duration::from_millis(10))) {
                Ok(count) => {
                    self.check()?;
                    return Ok(count);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                Err(_) => return Err(HandlerFailure::Operator(Error::Io)),
            }
        }
    }

    fn read(&mut self, stream: &mut UnixStream, bytes: &mut [u8]) -> Result<usize, HandlerFailure> {
        self.transfer(|wait| {
            stream.set_read_timeout(Some(wait))?;
            stream.read(bytes)
        })
    }

    fn exact(
        &mut self,
        stream: &mut UnixStream,
        mut bytes: &mut [u8],
    ) -> Result<(), HandlerFailure> {
        while !bytes.is_empty() {
            let n = self.read(stream, bytes)?;
            if n == 0 {
                return Err(HandlerFailure::Operator(Error::InvalidFrame));
            }
            bytes = &mut bytes[n..];
        }
        Ok(())
    }

    fn submission(&mut self, stream: &mut UnixStream) -> Result<Vec<u8>, HandlerFailure> {
        let mut prefix = [0; 4];
        self.exact(stream, &mut prefix)?;
        let length = u32::from_be_bytes(prefix) as usize;
        if !(1..=MAX_FRAME).contains(&length) {
            return Err(HandlerFailure::Operator(Error::InvalidFrame));
        }
        let mut body = vec![0; length];
        self.exact(stream, &mut body)?;
        if self.read(stream, &mut [0])? != 0 {
            return Err(HandlerFailure::Operator(Error::InvalidFrame));
        }
        Ok(body)
    }

    fn send(&mut self, stream: &mut UnixStream, body: &[u8]) -> Result<(), HandlerFailure> {
        if !(1..=MAX_REPLY).contains(&body.len()) {
            return Err(HandlerFailure::Operator(Error::InvalidFrame));
        }
        for mut bytes in [&(body.len() as u32).to_be_bytes()[..], body] {
            while !bytes.is_empty() {
                let n = self.transfer(|wait| {
                    stream.set_write_timeout(Some(wait))?;
                    stream.write(bytes)
                })?;
                if n == 0 {
                    return Err(HandlerFailure::Operator(Error::Io));
                }
                bytes = &bytes[n..];
            }
        }
        Ok(())
    }
}

impl DeviceReview {
    #[cfg(test)]
    pub(crate) fn confirm_device(
        &mut self,
        recording: &mut Recording,
    ) -> Result<RecordedDevice<'_>, HandlerFailure> {
        self.confirm(recording, Duration::ZERO)
    }

    pub(super) fn confirm_for_dispatch(
        &mut self,
        recording: &mut Recording,
    ) -> Result<RecordedDevice<'_>, HandlerFailure> {
        let required = self
            .route
            .schedule()
            .map_err(|_| HandlerFailure::Deadline)?
            .dispatch;
        self.confirm(recording, required)
    }

    fn confirm(
        &mut self,
        recording: &mut Recording,
        required: Duration,
    ) -> Result<RecordedDevice<'_>, HandlerFailure> {
        // Take before any fallible work. The retained material alone cannot
        // begin a second challenge even if this call fails before submission.
        let Waiting {
            mut operator,
            lease,
            cancellation,
            last_wall,
        } = self.waiting.take().ok_or(HandlerFailure::Route)?;
        *recording = Recording::NotStarted;
        let material = &self.material;
        let scope = material.scope();
        if !material.is_device_replacement() || !self.proposal.is_device_replacement() {
            return Err(HandlerFailure::Route);
        }
        let mut clock = Window {
            cancellation,
            deadline: operator.deadline,
            expires: scope.expires_at_utc_seconds.min(operator.expires),
            wall: last_wall,
        };
        lease
            .check_handler(clock.check()?, operator.account, material)
            .map_err(HandlerFailure::Material)?;
        let reviewed = material.reviewed().map_err(HandlerFailure::Material)?;
        self.route
            .destination(scope.gateway, material.target())
            .map_err(|_| HandlerFailure::Route)?;
        clock.reserve(required)?;
        let review = material
            .review(&self.proposal)
            .map_err(HandlerFailure::Material)?;
        operator.require_waiting()?;
        let (mut journal, receipt) = self.before.with_readback(|before| {
            let (pending, ready) = lease
                .present(review, &reviewed, scope, &before, clock.check()?)
                .map_err(HandlerFailure::Material)?;
            let (limit, expires) = pending.limits().map_err(HandlerFailure::Material)?;
            clock.deadline = clock.deadline.min(limit);
            clock.expires = clock.expires.min(expires);
            pending
                .check_device_page(clock.check()?, operator.account, material)
                .map_err(HandlerFailure::Material)?;
            operator.require_waiting()?;
            let authentication = pending
                .authentication_limits()
                .map_err(HandlerFailure::Material)?;
            let mut submission = clock.submission_window(required, authentication)?;
            let ready = submission.review_body(&ready)?;
            submission.send(&mut operator.stream, &ready)?;
            let body = submission.submission(&mut operator.stream)?;
            pending
                .check_device_page(submission.check()?, operator.account, material)
                .map_err(HandlerFailure::Material)?;
            submission.check()?;
            clock.wall = submission.wall;
            clock.reserve(required)?;
            let now = clock.check()?;
            *recording = Recording::Uncertain;
            pending
                .submit(&body, &reviewed, scope, &before, now)
                .map_err(HandlerFailure::Material)
        })?;

        // The assertion and header already exist. Any later refusal consumes
        // this journal. The client can only receive a recording receipt.
        let delivery = (|| {
            journal
                .bind_device_review(clock.check()?, clock.deadline)
                .map_err(|_| HandlerFailure::Dispatch)?;
            #[cfg(test)]
            if operator.interrupt_receipt {
                return Err(HandlerFailure::Operator(Error::Io));
            }
            clock.reserve(required)?;
            clock.send(&mut operator.stream, &receipt)?;
            *recording = Recording::ReceiptSent;
            #[cfg(test)]
            if self.cancel_after_receipt {
                clock.cancellation.cancel();
            }
            journal
                .bind_device_review(clock.check()?, clock.deadline)
                .map_err(|_| HandlerFailure::Dispatch)?;
            clock.check()?;
            Ok(())
        })();
        if let Err(error) = delivery {
            journal
                .refuse_device_review(clock.wall.as_secs())
                .map_err(|_| HandlerFailure::Dispatch)?;
            return Err(error);
        }
        Ok(RecordedDevice {
            route: &self.route,
            journal,
            reviewed,
            clock,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> Window {
        let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        Window {
            cancellation: Cancellation::default(),
            deadline: Instant::now() + Duration::from_secs(5),
            expires: wall.as_secs() + 4,
            wall,
        }
    }

    #[test]
    fn device_review_submission_cutoff_cannot_extend_a_challenge_or_the_full_session() {
        let mut original = window();
        let initial_deadline = original.deadline;
        let initial_expiry = original.expires;
        let authentication = (initial_deadline, initial_expiry);
        assert!(
            original
                .submission_window(Duration::from_secs(5), authentication)
                .is_err()
        );
        let review = original
            .submission_window(Duration::from_secs(1), authentication)
            .unwrap();
        assert!(review.deadline <= original.deadline - Duration::from_secs(1));
        assert!(review.expires < initial_expiry);
        assert_eq!(original.expires, initial_expiry);
        assert!(original.deadline <= initial_deadline);
        let page = serde_json::json!({"schema":2,"status":"device_replacement_ready",
            "physical_authorization":false,"expires_at_utc_seconds":initial_expiry,
            "proposal":"literal reviewed bytes","options":{"challenge":"untouched"}});
        let bytes = serde_json::to_vec(&page).unwrap();
        let mut expected = page;
        expected["expires_at_utc_seconds"] = review.expires.into();
        let displayed: serde_json::Value =
            serde_json::from_slice(&review.review_body(&bytes).unwrap()).unwrap();
        assert_eq!(displayed, expected);
        expected["expires_at_utc_seconds"] = (review.expires - 1).into();
        assert!(
            review
                .review_body(&serde_json::to_vec(&expected).unwrap())
                .is_err()
        );
        assert!(review.review_body(b"{}").is_err());
    }

    #[test]
    fn precise_rollback_and_both_exclusive_deadlines_stop_the_review() {
        let mut gate = window();
        let initial = Instant::now();
        let wall = gate.wall;
        gate.observe(initial, wall).unwrap();
        let cap = gate.deadline;
        assert_eq!(cap, initial + (Duration::from_secs(gate.expires) - wall));
        gate.observe(initial + Duration::from_millis(1), wall)
            .unwrap();
        assert_eq!(gate.deadline, cap);
        assert_eq!(
            gate.observe(initial, wall - Duration::from_nanos(1)),
            Err(HandlerFailure::Deadline)
        );
        assert_eq!(gate.observe(cap, wall), Err(HandlerFailure::Deadline));
        assert_eq!(
            gate.observe(initial, Duration::from_secs(gate.expires)),
            Err(HandlerFailure::Deadline)
        );
    }

    #[test]
    fn device_review_keeps_authentication_and_operational_reserves_independent() {
        for (reserve, auth_seconds, upper) in [(96, 120, 104), (10, 120, 120), (96, 60, 60)] {
            let mut original = window();
            original.deadline = Instant::now() + Duration::from_secs(200);
            original.expires = original.wall.as_secs() + 200;
            let operational = original.deadline;
            let expires = original.expires;
            let authentication = (
                Instant::now() + Duration::from_secs(auth_seconds),
                original.wall.as_secs() + auth_seconds,
            );
            let before = Instant::now();
            let submission = original
                .submission_window(Duration::from_secs(reserve), authentication)
                .unwrap();
            assert!(submission.deadline <= operational - Duration::from_secs(reserve));
            assert!(submission.deadline <= authentication.0);
            assert!(submission.deadline <= before + Duration::from_secs(upper));
            assert!(submission.expires <= authentication.1);
            assert!(submission.expires <= expires - reserve);
            assert_eq!(original.expires, expires);
            assert!(original.deadline <= operational);
        }
    }

    #[test]
    fn partial_prefix_body_and_missing_half_close_do_not_renew_the_reader() {
        for bytes in [vec![0], vec![0, 0, 0, 2, 1], vec![0, 0, 0, 1, 1]] {
            let (mut server, mut client) = UnixStream::pair().unwrap();
            client.write_all(&bytes).unwrap();
            let mut gate = window();
            gate.deadline = Instant::now() + Duration::from_millis(50);
            assert_eq!(gate.submission(&mut server), Err(HandlerFailure::Deadline));
        }
    }

    #[test]
    fn cancellation_while_waiting_for_end_of_input_and_invalid_lengths_fail_closed() {
        let (mut server, mut client) = UnixStream::pair().unwrap();
        client.write_all(&[0, 0, 0, 1, 1]).unwrap();
        let mut gate = window();
        let signal = gate.cancellation.clone();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(Duration::from_millis(20));
                signal.cancel();
            });
            assert_eq!(gate.submission(&mut server), Err(HandlerFailure::Cancelled));
        });
        for length in [0, MAX_FRAME as u32 + 1, u32::MAX] {
            let (mut server, mut client) = UnixStream::pair().unwrap();
            client.write_all(&length.to_be_bytes()).unwrap();
            assert_eq!(
                window().submission(&mut server),
                Err(HandlerFailure::Operator(Error::InvalidFrame))
            );
        }
    }
}
