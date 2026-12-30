// SPDX-License-Identifier: Apache-2.0
//! One private application review on an already accepted operator socket.
//! No listener, plan selection, enrollment or installed execution path.
pub(crate) mod device_before;
use super::{
    Error, ExpectedOperator, MAX_FRAME, SESSION_TIMEOUT, getegid, geteuid, now, read_exact,
    remaining, require_operator_peer, unique_json, write_reply,
};
use crate::operator_browser::review_client::connection_probe::{FRAME_LIMIT, Proof};
use crate::root_passkey::replacement::{
    step_journal::{
        StepJournal,
        connected::{Failure as LinkFailure, Report as DispatchReport, SamplingReport},
    },
    successor::{RouteLease, material::Prepared},
};
use knust::protocol::AuthorizeRequest;
use knx_selected_product_parser::glass_lite_plan::{
    OperatorReview, ProposalScope, Readback, Reviewed,
};
use std::{
    io::Read,
    net::Ipv4Addr,
    os::unix::net::UnixStream,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(crate) struct Operator {
    account: (u32, u32),
    stream: UnixStream,
    deadline: Instant,
    pub(crate) expires: u64,
    #[cfg(test)]
    pub(crate) interrupt_receipt: bool,
}

impl Operator {
    /// Policy comes from the qualified host, never from a request.
    pub(crate) fn accept(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
            return Err(Error::RootServiceRequired);
        }
        Self::admit(stream, policy)
    }

    #[cfg(test)]
    pub(crate) fn synthetic(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        Self::admit(stream, policy)
    }

    #[cfg(test)]
    pub(crate) fn expire_for_fixture(&mut self) {
        self.deadline = Instant::now();
    }

    fn admit(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        Self::admit_until(stream, policy, Self::session_deadline()?, None)
    }

    #[cfg(test)]
    pub(crate) fn synthetic_until(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: &Cancellation,
    ) -> Result<Self, Error> {
        Self::admit_until(stream, policy, deadline, Some(cancellation))
    }

    #[cfg(not(test))]
    pub(crate) fn accept_until(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: &Cancellation,
    ) -> Result<Self, Error> {
        if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
            return Err(Error::RootServiceRequired);
        }
        Self::admit_until(stream, policy, deadline, Some(cancellation))
    }

    pub(crate) fn session_deadline() -> Result<Instant, Error> {
        Instant::now()
            .checked_add(SESSION_TIMEOUT)
            .ok_or(Error::Timeout)
    }

    pub(crate) fn device_session_deadline() -> Result<Instant, Error> {
        Instant::now()
            .checked_add(Duration::from_secs(
                crate::root_passkey::DEVICE_REPLACEMENT_LIFETIME,
            ))
            .ok_or(Error::Timeout)
    }

    fn admit_until(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: Option<&Cancellation>,
    ) -> Result<Self, Error> {
        let (session, request) = Self::receive(stream, policy, deadline, cancellation, MAX_FRAME)?;
        if request != serde_json::json!({"schema": 1, "operation": "begin_replacement"}) {
            return Err(Error::InvalidRequest);
        }
        Ok(session)
    }

    // The check consumes the socket. A diagnostic frame never yields an
    // Operator to the caller, even when it comes from the enrolled account.
    pub(crate) fn probe_until(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: &Cancellation,
        selected: &[u8; 32],
    ) -> Result<(UnixStream, Proof), Error> {
        #[cfg(not(test))]
        if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
            return Err(Error::RootServiceRequired);
        }
        let (mut session, request) =
            Self::receive(stream, policy, deadline, Some(cancellation), FRAME_LIMIT)?;
        let proof = Proof::for_request(&request, selected).ok_or(Error::InvalidRequest)?;
        if session.read_some(&mut [0], cancellation)? != 0 {
            return Err(Error::InvalidFrame);
        }
        session.recheck_peer(policy)?;
        Ok((session.stream, proof))
    }

    // Use the received peer throughout. The second descriptor can only
    // send evidence on that same connection after the single submission.
    pub(crate) fn capture_until(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: &Cancellation,
        proposal: &str,
    ) -> Result<(Self, UnixStream), Error> {
        #[cfg(not(test))]
        if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
            return Err(Error::RootServiceRequired);
        }
        let (session, request) =
            Self::receive(stream, policy, deadline, Some(cancellation), FRAME_LIMIT)?;
        if request != crate::operator_browser::review_client::capture::command(proposal) {
            return Err(Error::InvalidRequest);
        }
        let copy = session.stream.try_clone().map_err(|_| Error::Io)?;
        Ok((session, copy))
    }

    fn receive(
        stream: UnixStream,
        policy: &ExpectedOperator,
        deadline: Instant,
        cancellation: Option<&Cancellation>,
        limit: usize,
    ) -> Result<(Self, serde_json::Value), Error> {
        let peer = require_operator_peer(&stream, policy)?;
        if !policy.permits_assertion(&peer) {
            return Err(Error::OperatorPeerDenied);
        }
        crate::macos_service::prepare_accepted_stream(&stream).map_err(|_| Error::Io)?;
        remaining(deadline)?;
        let mut session = Self {
            account: (peer.uid(), peer.gid()),
            stream,
            deadline,
            expires: u64::MAX,
            #[cfg(test)]
            interrupt_receipt: false,
        };
        let request = unique_json(&session.read_body_until(cancellation, limit)?)
            .map_err(|_| Error::InvalidRequest)?;
        session.recheck_peer(policy)?;
        Ok((session, request))
    }

    fn recheck_peer(&self, policy: &ExpectedOperator) -> Result<(), Error> {
        let peer = require_operator_peer(&self.stream, policy)?;
        if (peer.uid(), peer.gid()) != self.account || !policy.permits_assertion(&peer) {
            return Err(Error::OperatorPeerDenied);
        }
        Ok(())
    }

    fn read_body(&mut self) -> Result<Vec<u8>, Error> {
        self.read_body_until(None, MAX_FRAME)
    }

    fn read_part(
        &mut self,
        bytes: &mut [u8],
        cancellation: Option<&Cancellation>,
    ) -> Result<(), Error> {
        let Some(cancellation) = cancellation else {
            return read_exact(&mut self.stream, bytes, self.deadline);
        };
        let mut remaining_bytes = bytes;
        while !remaining_bytes.is_empty() {
            let n = self.read_some(remaining_bytes, cancellation)?;
            if n == 0 {
                return Err(Error::InvalidFrame);
            }
            remaining_bytes = &mut remaining_bytes[n..];
        }
        Ok(())
    }

    fn read_some(&mut self, bytes: &mut [u8], cancellation: &Cancellation) -> Result<usize, Error> {
        loop {
            if cancellation.cancelled() {
                return Err(Error::Timeout);
            }
            self.stream
                .set_read_timeout(Some(
                    remaining(self.deadline)?.min(std::time::Duration::from_millis(10)),
                ))
                .map_err(|_| Error::Io)?;
            match self.stream.read(bytes) {
                Ok(n) => {
                    if cancellation.cancelled() {
                        return Err(Error::Timeout);
                    }
                    remaining(self.deadline)?;
                    return Ok(n);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::Interrupted
                    ) => {}
                Err(_) => return Err(Error::Io),
            }
        }
    }

    fn read_body_until(
        &mut self,
        cancellation: Option<&Cancellation>,
        limit: usize,
    ) -> Result<Vec<u8>, Error> {
        let mut size = [0; 4];
        self.read_part(&mut size, cancellation)?;
        let len = u32::from_be_bytes(size) as usize;
        if len == 0 || len > limit {
            return Err(Error::InvalidFrame);
        }
        let mut body = vec![0; len];
        self.read_part(&mut body, cancellation)?;
        Ok(body)
    }

    fn reply(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let value = unique_json(bytes).map_err(|_| Error::InvalidFrame)?;
        write_reply(&mut self.stream, &value, self.deadline)
    }

    /// Only the host can supply the lease, review and observations. Consume
    /// the socket and verify the sole submission before returning a journal.
    pub(crate) fn review<'p>(
        self,
        lease: RouteLease,
        review: OperatorReview<'_>,
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
    ) -> Result<StepJournal<'p>, Error> {
        let (journal, delivery) = self.review_retaining(lease, review, reviewed, scope, before)?;
        delivery?;
        Ok(journal)
    }

    // Keep a durably created journal available even if receipt delivery fails.
    // The composed handler must consume it into a no-contact terminal report.
    fn review_retaining<'p>(
        mut self,
        lease: RouteLease,
        review: OperatorReview<'_>,
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
    ) -> Result<(StepJournal<'p>, Result<(), Error>), Error> {
        // Device reviews must consume the original continuous observation.
        if review.proposal().is_device_replacement() {
            return Err(Error::VerificationFailed);
        }
        remaining(self.deadline)?;
        let (pending, ready) = lease
            .present(review, reviewed, scope, before, now()?)
            .map_err(|_| Error::VerificationFailed)?;
        self.reply(&ready)?;
        let body = self.read_body()?;
        // No pipelined or second credential. The page bridge closes its
        // write half after the submission while awaiting the receipt.
        self.stream
            .set_read_timeout(Some(remaining(self.deadline)?))
            .map_err(|_| Error::Io)?;
        if self.stream.read(&mut [0]).map_err(|_| Error::Io)? != 0 {
            return Err(Error::InvalidFrame);
        }
        remaining(self.deadline)?;
        let (journal, receipt) = pending
            .submit(&body, reviewed, scope, before, now()?)
            .map_err(|_| Error::VerificationFailed)?;
        // A lost receipt cannot reopen the durable reservation. Preserve the
        // journal on send failure or timeout so the composed handler can stop
        // it without contact and retain a durable terminal report.
        #[cfg(test)]
        if self.interrupt_receipt && self.stream.shutdown(std::net::Shutdown::Write).is_err() {
            return Ok((journal, Err(Error::Io)));
        }
        let delivery = self
            .reply(&receipt)
            .and_then(|_| remaining(self.deadline).map(|_| ()));
        Ok((journal, delivery))
    }
}

/// Shared cancellation is latched. No API can clear it after interruption.
#[derive(Clone, Default)]
pub(crate) struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    pub(crate) fn flag(&self) -> &AtomicBool {
        &self.0
    }

    pub(crate) fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub(crate) fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HandlerFailure {
    Operator(Error),
    Material(crate::root_passkey::Error),
    Sampling(LinkFailure),
    Route,
    Cancelled,
    Deadline,
    Dispatch,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Recording {
    NotStarted,
    Uncertain,
    ReceiptSent,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct HandlerReport {
    pub(crate) result: Result<(), HandlerFailure>,
    pub(crate) sampling: SamplingReport,
    pub(crate) recording: Recording,
    pub(crate) dispatch: Option<DispatchReport>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct BeforeReport {
    pub(crate) cleanup: crate::root_passkey::replacement::step_journal::connected::Cleanup,
    pub(crate) elapsed_ms: Option<u64>,
}

/// The operator, qualified selection and original route lock move together.
/// Only the endpoint can construct the production admission.
pub(crate) struct Handler {
    operator: Operator,
    lease: RouteLease,
    material: Prepared,
    cancellation: Cancellation,
    last_wall: Duration,
}

impl Handler {
    pub(crate) fn admitted(admission: crate::macos_service::review_endpoint::Admission) -> Self {
        let (operator, lease, material, cancellation, last_wall) = admission.into_parts();
        Self {
            operator,
            lease,
            material,
            cancellation,
            last_wall,
        }
    }

    #[cfg(test)]
    pub(crate) fn new(
        operator: Operator,
        lease: RouteLease,
        material: Prepared,
        cancellation: Cancellation,
    ) -> Self {
        Self {
            operator,
            lease,
            material,
            cancellation,
            last_wall: Duration::ZERO,
        }
    }

    pub(crate) fn run_loopback(self, key: AuthorizeRequest) -> HandlerReport {
        let mut report = HandlerReport {
            result: Ok(()),
            sampling: SamplingReport::default(),
            recording: Recording::NotStarted,
            dispatch: None,
        };
        report.result = self.drive(key, &mut report);
        report
    }

    fn drive(
        self,
        key: AuthorizeRequest,
        report: &mut HandlerReport,
    ) -> Result<(), HandlerFailure> {
        let Self {
            operator,
            lease,
            material,
            cancellation,
            last_wall: _,
        } = self;
        let deadline = operator.deadline;
        if cancellation.cancelled() {
            return Err(HandlerFailure::Cancelled);
        }
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| HandlerFailure::Deadline)?;
        let left = remaining(deadline).map_err(HandlerFailure::Operator)?;
        // Round down, never renew the admitted connection or immutable scope.
        let channel_expires = wall
            .checked_add(left)
            .ok_or(HandlerFailure::Deadline)?
            .as_secs();
        let scope = material.scope();
        let (gateway, _) = lease.route();
        if material.is_device_replacement()
            || *gateway.ip() != Ipv4Addr::LOCALHOST
            || gateway.port() == 0
        {
            return Err(HandlerFailure::Route);
        }
        lease
            .check_handler(
                now().map_err(HandlerFailure::Operator)?,
                operator.account,
                &material,
            )
            .map_err(HandlerFailure::Material)?;
        let reviewed = material.reviewed().map_err(HandlerFailure::Material)?;
        let (lease, sample) = lease
            .sample_loopback(
                &reviewed,
                material.target(),
                &cancellation.0,
                scope.expires_at_utc_seconds.min(channel_expires),
                &mut report.sampling,
            )
            .map_err(HandlerFailure::Sampling)?;
        remaining(deadline).map_err(HandlerFailure::Operator)?;
        if cancellation.cancelled() {
            return Err(HandlerFailure::Cancelled);
        }
        sample.with_readback(|before| {
            let proposal = material
                .proposal(&before, now().map_err(HandlerFailure::Operator)?)
                .map_err(HandlerFailure::Material)?;
            let review = material
                .review(&proposal)
                .map_err(HandlerFailure::Material)?;
            remaining(deadline).map_err(HandlerFailure::Operator)?;
            if cancellation.cancelled() {
                return Err(HandlerFailure::Cancelled);
            }
            report.recording = Recording::Uncertain;
            let (journal, delivery) = operator
                .review_retaining(lease, review, &reviewed, scope, &before)
                .map_err(HandlerFailure::Operator)?;
            if delivery.is_ok() {
                report.recording = Recording::ReceiptSent;
            }
            let cancelled = cancellation.cancelled();
            // Receipt loss or any observed interruption selects a separate,
            // permanently true flag. External callers cannot revive authority.
            let stop = AtomicBool::new(true);
            let cancel = if delivery.is_err() || cancelled {
                &stop
            } else {
                &cancellation.0
            };
            let dispatch = journal.run_loopback(&reviewed, cancel, key);
            let succeeded = dispatch.result.is_ok();
            report.dispatch = Some(dispatch);
            delivery.map_err(HandlerFailure::Operator)?;
            if cancelled {
                return Err(HandlerFailure::Cancelled);
            }
            if succeeded {
                Ok(())
            } else {
                Err(HandlerFailure::Dispatch)
            }
        })
    }
}
