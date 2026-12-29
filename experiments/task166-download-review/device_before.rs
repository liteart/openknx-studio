// SPDX-License-Identifier: Apache-2.0
//! A read-only observation for one authenticated, already locked operator.
//! Prepared proposals carry neither a credential nor permission to write.
#[path = "device_review.rs"]
pub(crate) mod device_review;
use super::{
    BeforeReport, Cancellation, Error, Handler, HandlerFailure, LinkFailure, Operator, Prepared,
    RouteLease, remaining,
};
use crate::root_passkey::replacement::step_journal::connected::{Sample, continuous_before};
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

/// Keep the exact samples and qualified admission together for the eventual
/// consuming challenge. Dropping the value abandons this operator connection.
pub(crate) struct DeviceReview {
    #[cfg(test)]
    observed_peer: SocketAddrV4,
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
        if now < *observed || now.as_secs() >= self.material.scope().expires_at_utc_seconds {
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
            expires: scope.expires_at_utc_seconds,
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
        report.elapsed_ms = Some(u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX));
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
            #[cfg(test)]
            observed_peer: gateway,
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
