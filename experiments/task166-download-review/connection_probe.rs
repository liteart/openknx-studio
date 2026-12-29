// SPDX-License-Identifier: Apache-2.0
//! A diagnostic exchange on a dedicated connection. There is no review or
//! submission state, and a response from another exchange cannot match.
use super::{
    Error, REPLACEMENT_SOCKET, connect_service, geteuid, json, remaining, response,
    trusted_service, write_bounded_frame,
};
use security_framework::random::SecRandom;
use serde_json::Value;
use std::{
    io::Read,
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant},
};

pub(crate) const FRAME_LIMIT: usize = 512;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Proof {
    pub(crate) correlation: String,
    pub(crate) proposal_sha256: String,
}

pub(super) fn valid(value: &str) -> bool {
    value.len() == 64
        && value.bytes().any(|b| b != b'0')
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn request(correlation: &str) -> Value {
    json!({"schema":1, "operation":"check_replacement_connection", "correlation":correlation})
}

impl Proof {
    pub(crate) fn for_request(command: &Value, proposal: &[u8; 32]) -> Option<Self> {
        let correlation = command.get("correlation")?.as_str()?;
        if !valid(correlation) || command != &request(correlation) || proposal == &[0; 32] {
            return None;
        }
        Some(Self {
            correlation: correlation.to_owned(),
            proposal_sha256: hex(proposal),
        })
    }

    pub(crate) fn reply(&self) -> Value {
        json!({"schema":1, "operation":"replacement_connection_checked",
               "correlation":self.correlation, "proposal_sha256":self.proposal_sha256})
    }

    fn matching_reply(body: &Value, correlation: String) -> Result<Self, Error> {
        let proposal = body["proposal_sha256"]
            .as_str()
            .filter(|s| valid(s))
            .ok_or(Error::InvalidReply)?;
        let proof = Self {
            correlation,
            proposal_sha256: proposal.to_owned(),
        };
        if &proof.reply() != body {
            return Err(Error::InvalidReply);
        }
        Ok(proof)
    }
}

pub(super) fn require_eof(stream: &mut UnixStream, deadline: Instant) -> Result<(), Error> {
    // The shared frame reader leaves the socket nonblocking. Do not
    // grant the service a fresh timeout to finish the exchange.
    loop {
        remaining(deadline)?;
        match stream.read(&mut [0]) {
            Ok(0) => break,
            Ok(_) => return Err(Error::InvalidReply),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => super::super::pause(deadline)?,
            Err(_) => return Err(Error::Io),
        }
    }
    remaining(deadline).map(drop)
}

fn exchange(
    mut stream: UnixStream,
    deadline: Instant,
    trusted: impl Fn(&UnixStream) -> bool,
) -> Result<Proof, Error> {
    if !trusted(&stream) {
        return Err(Error::ServiceUnavailable);
    }
    let mut bytes = [0; 32];
    SecRandom::default()
        .copy_bytes(&mut bytes)
        .map_err(|_| Error::RandomUnavailable)?;
    let correlation = hex(&bytes);
    if !valid(&correlation) {
        return Err(Error::RandomUnavailable);
    }
    write_bounded_frame(&mut stream, &request(&correlation), FRAME_LIMIT, deadline)?;
    stream.shutdown(Shutdown::Write).map_err(|_| Error::Io)?;
    let (body, _) = response(&mut stream, deadline, FRAME_LIMIT)?;
    let proof = Proof::matching_reply(&body, correlation)?;
    require_eof(&mut stream, deadline)?;
    if !trusted(&stream) {
        return Err(Error::ServiceUnavailable);
    }
    remaining(deadline)?;
    Ok(proof)
}

fn connect(
    path: &Path,
    deadline: Instant,
    trusted: impl Fn(&UnixStream) -> bool,
) -> Result<Proof, Error> {
    if geteuid().as_raw() == 0 {
        return Err(Error::OperatorRequired);
    }
    let stream = connect_service(path, deadline.min(Instant::now() + Duration::from_secs(2)))?;
    exchange(stream, deadline, trusted)
}

pub(crate) fn check(deadline: Instant) -> Result<Proof, Error> {
    connect(Path::new(REPLACEMENT_SOCKET), deadline, trusted_service)
}

#[cfg(test)]
pub(crate) fn fixture(
    directory: &Path,
    deadline: Instant,
    require_root: bool,
) -> Result<Proof, Error> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(directory).map_err(|_| Error::ServiceUnavailable)?;
    if !meta.is_dir() || meta.uid() != geteuid().as_raw() || meta.mode() & 0o7777 != 0o700 {
        return Err(Error::ServiceUnavailable);
    }
    let file = std::fs::File::open(directory).map_err(|_| Error::ServiceUnavailable)?;
    crate::macos_config::no_granting_acl(&file).map_err(|_| Error::ServiceUnavailable)?;
    let leaf = Path::new(REPLACEMENT_SOCKET)
        .file_name()
        .ok_or(Error::ServiceUnavailable)?;
    connect(&directory.join(leaf), deadline, |stream| {
        if require_root {
            trusted_service(stream)
        } else {
            crate::macos_peer::inspect_peer(stream).is_ok_and(|peer| {
                peer.uid() == geteuid().as_raw() && peer.gid() == nix::unistd::getegid().as_raw()
            })
        }
    })
}

#[cfg(test)]
mod tests;
