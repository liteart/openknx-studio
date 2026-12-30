// SPDX-License-Identifier: Apache-2.0
//! Receive a single closed journal on the operator's existing socket.
//! The browser receives only the recording receipt, never this transfer.
mod destination;
use super::{
    Client, Error, Purpose, REPLACEMENT_SOCKET, connect_service,
    connection_probe::{require_eof, valid},
    geteuid, json, read_exact, remaining, trusted_service, unique_json,
};
use destination::Destination;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant},
};

pub(crate) const MAGIC: &[u8] = b"OKNS-JOURNAL-1\n";
pub(crate) const MAX_JOURNAL: usize = 64 * 1024;

pub(crate) fn command(proposal: &str) -> Value {
    json!({"schema":1,"operation":"begin_replacement_with_journal","proposal_sha256":proposal})
}

pub(crate) struct Receiver {
    stream: UnixStream,
    trusted: fn(&UnixStream) -> bool,
    deadline: Instant,
    proposal: String,
    output: Destination,
}

// Check the envelope and association before filing. Full transcript,
// timing and independent plan checks still belong to the separate reader.
fn association(bytes: &[u8], proposal: &str) -> Result<(), Error> {
    let mut rows = bytes
        .strip_suffix(b"\n")
        .ok_or(Error::InvalidReply)?
        .split(|b| *b == b'\n');
    let mut row = || -> Result<Value, Error> {
        let line = rows
            .next()
            .filter(|s| !s.is_empty() && s.len() < 2048)
            .ok_or(Error::InvalidReply)?;
        let value: Value = unique_json(line).map_err(|_| Error::InvalidReply)?;
        if !value.is_object()
            || serde_json::to_vec(&value).map_err(|_| Error::InvalidReply)? != line
        {
            return Err(Error::InvalidReply);
        }
        Ok(value)
    };
    let first = row()?;
    if first["kind"] != "device_step_journal.v2"
        || first["schema"] != 2
        || first["proposal_sha256"] != proposal
        || first["physical_success"] != false
    {
        return Err(Error::InvalidReply);
    }
    for _ in 1..107 {
        row()?;
    }
    let last = row()?;
    #[cfg(test)]
    let kind = "device_rehearsal_terminal.v1";
    #[cfg(not(test))]
    let kind = "device_writer_terminal.v1";
    if rows.next().is_some()
        || last["kind"] != kind
        || last["proposal_sha256"] != proposal
        || last["result"] != "matching_after"
        || last["physical_success"] != false
        || last["quarantine"] != true
        || last["index"] != 53
    {
        return Err(Error::InvalidReply);
    }
    Ok(())
}

impl Receiver {
    pub(crate) fn collect(self) -> Result<String, Error> {
        let Self {
            mut stream,
            deadline,
            proposal,
            trusted,
            output,
        } = self;
        remaining(deadline)?;
        if !trusted(&stream) {
            return Err(Error::ServiceUnavailable);
        }
        output.verify_empty()?;
        let mut magic = [0; MAGIC.len()];
        read_exact(&mut stream, &mut magic, deadline)?;
        let mut selected = [0; 64];
        read_exact(&mut stream, &mut selected, deadline)?;
        if magic != MAGIC || selected != proposal.as_bytes() {
            return Err(Error::InvalidReply);
        }
        let mut digest = [0; 64];
        read_exact(&mut stream, &mut digest, deadline)?;
        let mut size = [0; 4];
        read_exact(&mut stream, &mut size, deadline)?;
        let size = u32::from_be_bytes(size) as usize;
        if !(1..=MAX_JOURNAL).contains(&size) {
            return Err(Error::InvalidReply);
        }
        let mut bytes = vec![0; size];
        read_exact(&mut stream, &mut bytes, deadline)?;
        require_eof(&mut stream, deadline)?;
        let hash: [u8; 32] = Sha256::digest(&bytes).into();
        let pin: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        if digest != pin.as_bytes() {
            return Err(Error::InvalidReply);
        }
        association(&bytes, &proposal)?;
        let current = || remaining(deadline).is_ok() && trusted(&stream);
        if !current() {
            return Err(Error::ServiceUnavailable);
        }
        output.file(&bytes, hash, current)?;
        if !current() {
            return Err(Error::ServiceUnavailable);
        }
        Ok(pin)
    }
}

fn connect(
    path: &Path,
    directory: &Path,
    proposal: &str,
    deadline: Instant,
    trusted: fn(&UnixStream) -> bool,
) -> Result<(Client, Vec<u8>, Receiver), Error> {
    if geteuid().as_raw() == 0 {
        return Err(Error::OperatorRequired);
    }
    if !valid(proposal) {
        return Err(Error::Arguments);
    }
    let review_end = deadline.min(Instant::now() + super::super::LIFETIME);
    remaining(review_end)?;
    let output = Destination::reserve(directory)?;
    let stream = connect_service(
        path,
        review_end.min(Instant::now() + Duration::from_secs(2)),
    )?;
    if !trusted(&stream) {
        return Err(Error::ServiceUnavailable);
    }
    let copy = stream.try_clone().map_err(|_| Error::Io)?;
    output.verify_empty()?;
    let (client, ready) = Client::start_with(stream, review_end, &command(proposal))?;
    if !matches!(client.purpose, Purpose::Device) || client.digest != proposal || !trusted(&copy) {
        return Err(Error::InvalidReply);
    }
    output.verify_empty()?;
    remaining(client.deadline())?;
    Ok((
        client,
        ready,
        Receiver {
            stream: copy,
            deadline,
            trusted,
            proposal: proposal.to_owned(),
            output,
        },
    ))
}

/// Only the explicit client can reserve an operator copy. No endpoint
/// or file name is supplied by the operator or the review page.
pub fn run(args: Vec<OsString>) -> Result<String, Error> {
    let [mode, pin] = args.as_slice() else {
        return Err(Error::Arguments);
    };
    if mode != "--review-and-collect" {
        return Err(Error::Arguments);
    }
    let proposal = pin.to_str().filter(|p| valid(p)).ok_or(Error::Arguments)?;
    let deadline = crate::operator_connection::review_channel::Operator::device_session_deadline()
        .map_err(|_| Error::Timeout)?;
    let (client, ready, receiver) = connect(
        Path::new(REPLACEMENT_SOCKET),
        Path::new("."),
        proposal,
        deadline,
        trusted_service,
    )?;
    super::super::review_browser::present(client, ready)?;
    receiver.collect()
}

#[cfg(test)]
pub(crate) fn fixture(
    parent: &Path,
    output: &Path,
    proposal: &str,
    deadline: Instant,
) -> Result<(Client, Vec<u8>, Receiver), Error> {
    let leaf = Path::new(REPLACEMENT_SOCKET)
        .file_name()
        .ok_or(Error::ServiceUnavailable)?;
    connect(&parent.join(leaf), output, proposal, deadline, |stream| {
        crate::macos_peer::inspect_peer(stream).is_ok_and(|peer| {
            peer.uid() == geteuid().as_raw() && peer.gid() == nix::unistd::getegid().as_raw()
        })
    })
}

#[cfg(test)]
mod tests;
