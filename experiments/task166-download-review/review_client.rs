// SPDX-License-Identifier: Apache-2.0
//! One service-side challenge per operator bridge. No caller-supplied plan.
use super::{
    Error, LIFETIME, MAX_COMMAND, SOCKET, connect_service, exchange, geteuid, json, read_exact,
    remaining, require_root_server, unique_json, write_all,
};
use std::{
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant},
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
    pub(super) fn connect() -> Result<(Self, Vec<u8>), Error> {
        if geteuid().as_raw() == 0 {
            return Err(Error::OperatorRequired);
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        let stream = connect_service(Path::new(SOCKET), deadline)?;
        if !trusted_service(&stream) {
            return Err(Error::ServiceUnavailable);
        }
        Self::start(stream)
    }

    #[cfg(test)]
    pub(crate) fn synthetic(stream: UnixStream) -> Result<(Self, Vec<u8>), Error> {
        Self::start(stream)
    }

    fn start(mut stream: UnixStream) -> Result<(Self, Vec<u8>), Error> {
        let deadline = Instant::now().checked_add(LIFETIME).ok_or(Error::Timeout)?;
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
