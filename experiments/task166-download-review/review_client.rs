// SPDX-License-Identifier: Apache-2.0
//! One service-side challenge per operator bridge. No caller-supplied plan.
use super::{
    Error, MAX_COMMAND, connect_service, exchange, geteuid, json, read_exact, remaining,
    require_root_server, unique_json, write_all,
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

    fn start(mut stream: UnixStream, deadline: Instant) -> Result<(Self, Vec<u8>), Error> {
        let ready = exchange(
            &mut stream,
            &json!({"schema":1,"operation":"begin_replacement"}),
            deadline,
        )?;
        let digest = ready["proposal_digest"]
            .as_str()
            .ok_or(Error::InvalidReply)?;
        if ready["status"] != "replacement_ready"
            || digest.len() != 64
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
        let body = serde_json::to_vec(&ready).map_err(|_| Error::InvalidReply)?;
        Ok((
            Self {
                stream,
                deadline,
                digest: digest.to_owned(),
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
        let mut size = [0; 4];
        read_exact(&mut self.stream, &mut size, self.deadline)?;
        let len = u32::from_be_bytes(size) as usize;
        if len == 0 || len > 1024 {
            return Err(Error::InvalidReply);
        }
        let mut bytes = vec![0; len];
        read_exact(&mut self.stream, &mut bytes, self.deadline)?;
        let receipt: serde_json::Value = unique_json(&bytes).map_err(|_| Error::InvalidReply)?;
        if receipt
            != json!({"schema":1, "status":"replacement_recorded","proposal_digest": self.digest})
        {
            return Err(Error::InvalidReply);
        }
        remaining(self.deadline)?;
        Ok(bytes)
    }
}
