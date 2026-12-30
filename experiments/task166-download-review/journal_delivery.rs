// SPDX-License-Identifier: Apache-2.0
//! A bound writer and its original authenticated, write-only return channel.
//! No journal path or caller-supplied result is accepted.
use super::{
    Cancellation, Duration, Endpoint, Error, Handler, Instant, Operator, UnixStream, clock,
};
use crate::{
    macos_peer::inspect_peer,
    operator_browser::review_client::capture::{MAGIC, MAX_JOURNAL},
    operator_connection::review_channel::HandlerFailure,
};
use std::{io::Write, net::Shutdown};

// Carve transmission time out of the existing session before presenting
// the challenge. None of the device work can use this last interval.
const RESERVE: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub(crate) enum Failure {
    Admission(Error),
    Device(HandlerFailure),
    Delivery,
}

pub(crate) struct Captured {
    handler: Handler,
    stream: UnixStream,
    proposal: String,
    account: (u32, u32),
    cancellation: Cancellation,
    deadline: Instant,
    delivery_expires: Duration,
}

#[cfg(not(test))]
pub(crate) fn installed(
    cancellation: Cancellation,
    deadline: Instant,
) -> Result<Captured, Failure> {
    super::installed_device(cancellation, deadline)
        .and_then(Endpoint::capture)
        .map_err(Failure::Admission)
}

// A forward wall adjustment can make the wall cutoff control admission
// even when the monotonic clock still has ample time.
fn execution_expiry(delivery_expires: Duration) -> Result<Duration, Error> {
    delivery_expires.checked_sub(RESERVE).ok_or(Error::Expired)
}

impl Endpoint {
    pub(crate) fn capture(mut self) -> Result<Captured, Error> {
        if !self.prepared.is_device_replacement() {
            return Err(Error::Policy);
        }
        let proposal: String = self
            .prepared
            .selected_proposal_sha256()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let deadline = self.deadline;
        let delivery_expires = self.expires;
        self.expires = execution_expiry(delivery_expires)?;
        self.deadline = deadline.checked_sub(RESERVE).ok_or(Error::Expired)?;
        let stream = self.accept_first()?;
        let admitted = Operator::capture_until(
            stream,
            &self.policy,
            self.deadline,
            &self.cancellation,
            &proposal,
        );
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let (operator, stream) = admitted.map_err(Error::Admission)?;
        self.check_selected()?;
        Ok(Captured {
            stream,
            proposal,
            account: (self.policy.uid(), self.policy.gid()),
            cancellation: self.cancellation.clone(),
            deadline,
            delivery_expires,
            handler: self.handler(operator),
        })
    }
}

impl Captured {
    pub(crate) fn run(
        self,
        #[cfg(test)] peer: std::net::SocketAddrV4,
        #[cfg(test)] input: impl FnOnce(
            Instant,
            &std::sync::atomic::AtomicBool,
        ) -> Option<knust::protocol::AuthorizeRequest>,
    ) -> Result<String, Failure> {
        let Self {
            handler,
            mut stream,
            proposal,
            account,
            cancellation,
            deadline,
            delivery_expires,
        } = self;
        let run = handler.run_device(
            #[cfg(test)]
            peer,
            #[cfg(test)]
            input,
        );
        run.result.map_err(Failure::Device)?;
        let closed = run.closed_journal.ok_or(Failure::Delivery)?;
        let mut wall = closed.last_wall;
        let expires = delivery_expires.min(Duration::from_secs(closed.expires));
        let deadline = deadline.min(
            Instant::now()
                .checked_add(RESERVE)
                .ok_or(Failure::Delivery)?,
        );
        let mut gate = || -> Result<Duration, Failure> {
            let now = clock().map_err(|_| Failure::Delivery)?;
            if cancellation.cancelled() || now < wall || now >= expires {
                return Err(Failure::Delivery);
            }
            wall = now;
            deadline
                .checked_duration_since(Instant::now())
                .map(|left| left.min(expires.saturating_sub(now)))
                .filter(|left| !left.is_zero())
                .ok_or(Failure::Delivery)
        };
        let trusted = |stream: &UnixStream| {
            inspect_peer(stream).is_ok_and(|peer| (peer.uid(), peer.gid()) == account)
        };
        let bytes = closed.bytes();
        if bytes.is_empty() || bytes.len() > MAX_JOURNAL || !trusted(&stream) {
            return Err(Failure::Delivery);
        }
        stream
            .set_nonblocking(true)
            .map_err(|_| Failure::Delivery)?;
        let size = (bytes.len() as u32).to_be_bytes();
        for mut part in [
            MAGIC,
            proposal.as_bytes(),
            closed.digest().as_bytes(),
            &size,
            bytes,
        ] {
            while !part.is_empty() {
                let left = gate()?;
                match stream.write(part) {
                    Ok(0) => return Err(Failure::Delivery),
                    Ok(n) => part = &part[n..],
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(left.min(Duration::from_millis(2)))
                    }
                    Err(_) => return Err(Failure::Delivery),
                }
            }
        }
        gate()?;
        if !trusted(&stream) {
            return Err(Failure::Delivery);
        }
        stream
            .shutdown(Shutdown::Write)
            .map_err(|_| Failure::Delivery)?;
        gate()?;
        Ok(closed.digest().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_transfer_forward_wall_change_retains_delivery_time() {
        let outer = Duration::from_secs(200);
        let work = execution_expiry(outer).unwrap();
        let dispatch = Duration::from_secs(96);
        let monotonic_left = Duration::from_secs(150);
        let available = |wall| monotonic_left.min(work.saturating_sub(wall));
        assert!(available(Duration::from_secs(101)) > dispatch);
        assert_eq!(available(Duration::from_secs(102)), dispatch);
        // Forward correction leaves 97 s total, of which only 95 are usable.
        assert!(available(Duration::from_secs(103)) < dispatch);
        assert_eq!(outer - work, Duration::from_secs(2));
        assert!(execution_expiry(Duration::from_secs(1)).is_err());
    }
}
