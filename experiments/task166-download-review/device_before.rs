// SPDX-License-Identifier: Apache-2.0
//! A read-only observation for one authenticated, already locked operator.
//! Prepared proposals carry neither a credential nor permission to write.
#[path = "device_review.rs"]
pub(crate) mod device_review;
use super::{
    BeforeReport, Cancellation, Error, Handler, HandlerFailure, LinkFailure, Operator, Prepared,
    RouteLease, remaining,
};
use crate::root_passkey::replacement::step_journal::connected::{
    ClosedJournal, Sample, Schedule, continuous_before,
};
use knust::protocol::IndividualAddress;
use knx_selected_product_parser::glass_lite_plan::{DownloadProposal, Reviewed, Target};
use nix::sys::socket::{MsgFlags, recv};
use std::{
    net::SocketAddrV4,
    os::fd::AsRawFd,
    sync::atomic::AtomicBool,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Private destination. No other module can supply a gateway for device reads.
/// The test binary contains only the loopback transport choice.
pub(crate) struct SelectedBefore<'a> {
    gateway: SocketAddrV4,
    pub(crate) target: Target,
    pub(crate) reviewed: Reviewed<'a>,
    pub(crate) cancel: &'a AtomicBool,
    pub(crate) expires: u64,
    pub(crate) deadline: Instant,
}

impl SelectedBefore<'_> {
    pub(crate) fn destination(&self, actual: Target) -> Result<SocketAddrV4, LinkFailure> {
        if actual != self.target || actual.secure_required {
            return Err(LinkFailure::Route);
        }
        Ok(self.gateway)
    }
}

/// Bound to the one successful Before. Construction stays inside the
/// admitted handler. Recheck the destination before both later tunnels.
pub(crate) struct DeviceRoute {
    selected: SocketAddrV4,
    observed: SocketAddrV4,
    target: Target,
    elapsed: Duration,
}

impl DeviceRoute {
    pub(crate) fn destination(
        &self,
        expected: SocketAddrV4,
        target: Target,
    ) -> Result<SocketAddrV4, LinkFailure> {
        if expected != self.selected
            || !expected.ip().is_private()
            || expected.port() != 3671
            || self.target != target
            || target.secure_required
        {
            return Err(LinkFailure::Route);
        }
        #[cfg(not(test))]
        if self.observed != expected {
            return Err(LinkFailure::Route);
        }
        #[cfg(test)]
        if *self.observed.ip() != std::net::Ipv4Addr::LOCALHOST || self.observed.port() == 0 {
            return Err(LinkFailure::Route);
        }
        Ok(self.observed)
    }

    pub(crate) fn schedule(&self) -> Result<Schedule, LinkFailure> {
        Schedule::for_locked_before(self.elapsed)
    }

    #[cfg(not(test))]
    pub(crate) fn before_duration(&self) -> Duration {
        self.elapsed
    }

    #[cfg(not(test))]
    pub(crate) fn input(
        &self,
        deadline: Instant,
        cancellation: &AtomicBool,
    ) -> Option<knust::protocol::AuthorizeRequest> {
        super::device_input::request(deadline, cancellation).ok()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct DeviceRun {
    pub(crate) result: Result<(), HandlerFailure>,
    pub(crate) before: BeforeReport,
    pub(crate) recording: super::Recording,
    pub(crate) dispatch: Option<super::DispatchReport>,
    pub(crate) closed_journal: Option<ClosedJournal>,
}

/// Keep the exact samples and qualified admission together for the eventual
/// consuming challenge. Dropping the value abandons this operator connection.
pub(crate) struct DeviceReview {
    route: DeviceRoute,
    waiting: Option<Waiting>,
    #[cfg(test)]
    pub(crate) cancel_after_receipt: bool,
    material: Prepared,
    before: Sample,
    proposal: DownloadProposal,
}

struct Waiting {
    operator: Operator,
    lease: RouteLease,
    cancellation: Cancellation,
    last_wall: Duration,
}

#[cfg(test)]
impl DeviceReview {
    pub(crate) fn expire_for_fixture(&mut self) {
        self.waiting.as_mut().unwrap().operator.expire_for_fixture();
    }

    pub(crate) fn proposal_sha256(&self) -> &str {
        self.proposal.digest()
    }
}

impl Handler {
    fn check_device_window(&self, observed: &mut Duration) -> Result<(), HandlerFailure> {
        if self.cancellation.cancelled() {
            return Err(HandlerFailure::Cancelled);
        }
        remaining(self.operator.deadline).map_err(HandlerFailure::Operator)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| HandlerFailure::Deadline)?;
        if now < *observed
            || now.as_secs()
                >= self
                    .material
                    .scope()
                    .expires_at_utc_seconds
                    .min(self.operator.expires)
        {
            return Err(HandlerFailure::Deadline);
        }
        *observed = now;
        self.operator.require_waiting()
    }
}

impl Operator {
    fn require_waiting(&self) -> Result<(), HandlerFailure> {
        // Before a challenge, the client must be waiting for a response.
        // Reject EOF, preloaded bytes, and errors without consuming a frame.
        if !matches!(
            recv(
                self.stream.as_raw_fd(),
                &mut [0],
                MsgFlags::MSG_DONTWAIT | MsgFlags::MSG_PEEK
            ),
            Err(nix::errno::Errno::EAGAIN)
        ) {
            return Err(HandlerFailure::Operator(Error::InvalidFrame));
        }
        Ok(())
    }
}

impl Handler {
    /// One foreground ceremony. The non-test entry consumes just this
    /// admission. No caller can supply a destination or credential source.
    pub(crate) fn run_device(
        self,
        #[cfg(test)] peer: SocketAddrV4,
        #[cfg(test)] input: impl FnOnce(
            Instant,
            &AtomicBool,
        ) -> Option<knust::protocol::AuthorizeRequest>,
    ) -> DeviceRun {
        let mut run = DeviceRun {
            result: Ok(()),
            before: BeforeReport::default(),
            recording: super::Recording::NotStarted,
            dispatch: None,
            closed_journal: None,
        };
        run.result = (|| {
            let mut review = self.prepare_device(
                #[cfg(test)]
                peer,
                &mut run.before,
            )?;
            let recorded = review.confirm_for_dispatch(&mut run.recording)?;
            let (report, closed) = recorded.dispatch(
                #[cfg(test)]
                input,
            );
            let matched = report.result.is_ok() && closed.is_some();
            run.dispatch = Some(report);
            if !matched {
                return Err(HandlerFailure::Dispatch);
            }
            run.closed_journal = closed;
            Ok(())
        })();
        run
    }

    fn revalidate_device(&self, wall: &mut Duration) -> Result<(), HandlerFailure> {
        self.check_device_window(wall)?;
        self.lease
            .check_handler(wall.as_secs(), self.operator.account, &self.material)
            .map_err(HandlerFailure::Material)?;
        self.check_device_window(wall)
    }

    pub(crate) fn prepare_device(
        self,
        #[cfg(test)] peer: SocketAddrV4,
        report: &mut BeforeReport,
    ) -> Result<DeviceReview, HandlerFailure> {
        *report = BeforeReport::default();
        let scope = self.material.scope();
        let target = self.material.target();
        let (gateway, address) = self.lease.route();
        if !self.material.is_device_replacement()
            || scope.gateway != gateway
            || !gateway.ip().is_private()
            || gateway.port() != 3671
            || !scope.direct_line_confirmed
            || target.secure_required
            || IndividualAddress::from_raw(target.address).to_string() != address
        {
            return Err(HandlerFailure::Route);
        }
        #[cfg(test)]
        let gateway = {
            if *peer.ip() != std::net::Ipv4Addr::LOCALHOST || peer.port() == 0 {
                return Err(HandlerFailure::Route);
            }
            peer
        };
        let mut wall = self.last_wall;
        self.revalidate_device(&mut wall)?;
        let start = Instant::now();
        let selected = SelectedBefore {
            gateway,
            target,
            reviewed: self.material.reviewed().map_err(HandlerFailure::Material)?,
            cancel: &self.cancellation.0,
            expires: scope.expires_at_utc_seconds.min(self.operator.expires),
            deadline: self.operator.deadline.min(start + Duration::from_secs(90)),
        };
        let pending = self
            .lease
            .reserve_sample(wall.as_secs(), selected.expires)
            .map_err(|e| HandlerFailure::Sampling(e.into()))?;
        let sampled = self.check_device_window(&mut wall).and_then(|()| {
            self.lease
                .check_sampling(wall.as_secs(), &pending)
                .map_err(HandlerFailure::Material)?;
            self.check_device_window(&mut wall)?;
            continuous_before(&selected, &mut wall, &mut report.cleanup)
                .map_err(HandlerFailure::Sampling)
        });
        let elapsed = start.elapsed();
        report.elapsed_ms = Some(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX));
        // No contact or positive retirement permits removing the durable marker.
        // An ambiguous attempt survives all drops and blocks a new lease.
        if report.cleanup.gateway_close != Some(false) && report.cleanup.device_close != Some(false)
        {
            self.lease
                .release_closed_sample(pending)
                .map_err(|e| HandlerFailure::Sampling(e.into()))?;
        }
        let before = sampled?;
        self.revalidate_device(&mut wall)?;
        let proposal = before
            .with_readback(|image| self.material.proposal(&image, wall.as_secs()))
            .map_err(HandlerFailure::Material)?;
        self.check_device_window(&mut wall)?;
        Ok(DeviceReview {
            route: DeviceRoute {
                selected: scope.gateway,
                observed: gateway,
                target,
                elapsed,
            },
            #[cfg(test)]
            cancel_after_receipt: false,
            waiting: Some(Waiting {
                operator: self.operator,
                lease: self.lease,
                cancellation: self.cancellation,
                last_wall: wall,
            }),
            material: self.material,
            before,
            proposal,
        })
    }
}
