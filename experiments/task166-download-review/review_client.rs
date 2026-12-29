// SPDX-License-Identifier: Apache-2.0
//! One service-side challenge per operator bridge. No caller-supplied plan.
use super::review_bridge::Purpose;
use super::{
    Error, MAX_COMMAND, MAX_FRAME, connect_service, geteuid, json, read_exact, remaining,
    require_root_server, unique_json, write_all, write_bounded_frame,
};

pub(crate) const REPLACEMENT_SOCKET: &str =
    "/private/var/db/org.openknxstudio.operator/replacement.sock";
use std::{
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(crate) fn trusted_service(stream: &UnixStream) -> bool {
    require_root_server(stream).is_ok()
}

pub(crate) struct Client {
    stream: UnixStream,
    deadline: Instant,
    digest: String,
    purpose: Purpose,
}

// The property client accepts schema 1 only. Keep that rule local
// to that operation and decode the two replacement responses here.
fn response(
    stream: &mut UnixStream,
    deadline: Instant,
    maximum: usize,
) -> Result<(serde_json::Value, Vec<u8>), Error> {
    let mut size = [0; 4];
    read_exact(stream, &mut size, deadline)?;
    let len = u32::from_be_bytes(size) as usize;
    if len == 0 || len > maximum {
        return Err(Error::InvalidReply);
    }
    let mut bytes = vec![0; len];
    read_exact(stream, &mut bytes, deadline)?;
    let value = unique_json(&bytes).map_err(|_| Error::InvalidReply)?;
    remaining(deadline)?;
    Ok((value, bytes))
}

impl Client {
    pub(super) fn connect(deadline: Instant) -> Result<(Self, Vec<u8>), Error> {
        if geteuid().as_raw() == 0 {
            return Err(Error::OperatorRequired);
        }
        Self::connect_at(Path::new(REPLACEMENT_SOCKET), deadline, trusted_service)
    }

    fn connect_at(
        path: &Path,
        deadline: Instant,
        trusted: impl FnOnce(&UnixStream) -> bool,
    ) -> Result<(Self, Vec<u8>), Error> {
        let stream = connect_service(path, deadline.min(Instant::now() + Duration::from_secs(2)))?;
        if !trusted(&stream) {
            return Err(Error::ServiceUnavailable);
        }
        Self::start(stream, deadline)
    }

    fn start(stream: UnixStream, deadline: Instant) -> Result<(Self, Vec<u8>), Error> {
        Self::start_with(
            stream,
            deadline,
            &json!({"schema":1,"operation":"begin_replacement"}),
        )
    }

    fn start_with(
        mut stream: UnixStream,
        deadline: Instant,
        command: &serde_json::Value,
    ) -> Result<(Self, Vec<u8>), Error> {
        write_bounded_frame(&mut stream, command, MAX_COMMAND, deadline)?;
        let (ready, body) = response(&mut stream, deadline, MAX_FRAME)?;
        let digest = ready["proposal_digest"]
            .as_str()
            .ok_or(Error::InvalidReply)?;
        let purpose = Purpose::from_ready(&ready)?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::InvalidReply);
        }
        let expires = ready["expires_at_utc_seconds"]
            .as_u64()
            .ok_or(Error::InvalidReply)?;
        // Sample monotonic time first so the wall-clock conversion cannot
        // extend the effective service deadline through sampling latency.
        let sampled = Instant::now();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::Timeout)?;
        let until_expiry = Duration::from_secs(expires)
            .checked_sub(now)
            .filter(|duration| !duration.is_zero())
            .ok_or(Error::Timeout)?;
        let deadline = deadline.min(sampled.checked_add(until_expiry).ok_or(Error::Timeout)?);
        remaining(deadline)?;
        Ok((
            Self {
                stream,
                deadline,
                digest: digest.to_owned(),
                purpose,
            },
            body,
        ))
    }

    pub(super) fn deadline(&self) -> Instant {
        self.deadline
    }

    pub(crate) fn finish(mut self, body: &[u8]) -> Result<Vec<u8>, Error> {
        if body.is_empty() || body.len() > MAX_COMMAND {
            return Err(Error::InvalidHttp);
        }
        write_all(
            &mut self.stream,
            &(body.len() as u32).to_be_bytes(),
            self.deadline,
        )?;
        write_all(&mut self.stream, body, self.deadline)?;
        self.stream
            .shutdown(Shutdown::Write)
            .map_err(|_| Error::Io)?;
        let (receipt, bytes) = response(&mut self.stream, self.deadline, 1024)?;
        if receipt != self.purpose.receipt(&self.digest) {
            return Err(Error::InvalidReply);
        }
        remaining(self.deadline)?;
        Ok(bytes)
    }
}
