// SPDX-License-Identifier: Apache-2.0
//! Private records of a comparison made by the operator. These files can
//! be copied by their owner. They do not attest process exits or grant access.
use super::super::super::Snapshot;
use super::{Failure, checked_hex, socket, source};
use sha2::{Digest, Sha256};
use std::{ffi::OsStr, fs::File};

const HOST: &str = "connection-host.txt";
const CLIENT: &str = "connection-operator.txt";

pub(super) struct Pair {
    pub(super) review: source::Set,
    pub(super) digest: String,
    host: Snapshot,
    client: Snapshot,
}

fn matching(host: &[u8], client: &[u8], proposal: &str) -> Result<(), Failure> {
    if host != client {
        return Err(Failure::Source);
    }
    let suffix = format!("\nproposal_sha256={proposal}\nexit=0\n");
    let correlation = std::str::from_utf8(host)
        .ok()
        .and_then(|body| body.strip_prefix("connection_check.correlation="))
        .and_then(|body| body.strip_suffix(&suffix))
        .ok_or(Failure::Source)?;
    checked_hex(OsStr::new(correlation), 64).map_err(|_| Failure::Source)?;
    Ok(())
}

impl Pair {
    pub(super) fn read(
        operator: &File,
        uid: u32,
        review: source::Set,
        store: (u64, u64),
        stamp: socket::Stamp,
    ) -> Result<Self, Failure> {
        let read = |name| Snapshot::read_for(operator, name, 256, uid).map_err(|_| Failure::Source);
        let host = read(HOST)?;
        let client = read(CLIENT)?;
        matching(&host.bytes, &client.bytes, &review.proposal)?;
        // Both exit lines must have been written after the socket was
        // restricted. Reject clearly older records. Timestamps alone
        // cannot authenticate either command or the person observing it.
        if [&host, &client]
            .iter()
            .any(|file| file.stamp.mtime < stamp.changed || file.stamp.ctime < stamp.changed)
        {
            return Err(Failure::Source);
        }
        // The independent file pin already binds the operator, all six
        // reviewed files, the exact account manifest and proposal.
        let mut hash = Sha256::new();
        hash.update(b"openknx-studio.closed-diagnostic.v1\0");
        hash.update(review.pin.as_bytes());
        for value in [store.0, store.1, stamp.dev, stamp.ino] {
            hash.update(value.to_be_bytes());
        }
        hash.update(stamp.changed.0.to_be_bytes());
        hash.update(stamp.changed.1.to_be_bytes());
        for file in [&host, &client] {
            hash.update(file.name.as_bytes());
            hash.update([0]);
            hash.update(file.stamp.dev.to_be_bytes());
            hash.update(file.stamp.ino.to_be_bytes());
            for (seconds, nanos) in [file.stamp.mtime, file.stamp.ctime] {
                hash.update(seconds.to_be_bytes());
                hash.update(nanos.to_be_bytes());
            }
            hash.update((file.bytes.len() as u64).to_be_bytes());
            hash.update(&file.bytes);
        }
        let digest = source::hex(&hash.finalize());
        let pair = Self {
            review,
            digest,
            host,
            client,
        };
        pair.check(operator)?;
        Ok(pair)
    }

    pub(super) fn check(&self, operator: &File) -> Result<(), Failure> {
        self.review
            .recheck(operator)
            .and_then(|_| self.host.recheck(operator))
            .and_then(|_| self.client.recheck(operator))
            .map_err(|_| Failure::Source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_reports_require_two_exact_successful_and_correlated_records() {
        let digest = "2".repeat(64);
        let body = format!(
            "connection_check.correlation={}\nproposal_sha256={digest}\nexit=0\n",
            "1".repeat(64)
        );
        let good = body.as_bytes();
        assert_eq!(matching(good, good, &digest), Ok(()));
        for bad in [
            vec![],
            b"passed".to_vec(),
            vec![0xff],
            body.replace("exit=0\n", "").into_bytes(),
            body.replace("exit=0", "exit=1").into_bytes(),
            body.replace("exit=0", "exit=00").into_bytes(),
            body.replace("exit=0", "exit=0\nextra").into_bytes(),
            body.replace(&"1".repeat(64), &"A".repeat(64)).into_bytes(),
            body.replace(&"1".repeat(64), &"0".repeat(64)).into_bytes(),
            body.replace(&"1".repeat(64), &"a".repeat(63)).into_bytes(),
            body.replace(&digest, &"9".repeat(64)).into_bytes(),
            body.replace('\n', "\r\n").into_bytes(),
            body.repeat(2).into_bytes(),
        ] {
            assert!(matching(&bad, &bad, &digest).is_err());
            assert!(matching(&bad, good, &digest).is_err());
            assert!(matching(good, &bad, &digest).is_err());
        }
        let other = body.replace(&"1".repeat(64), &"3".repeat(64));
        assert!(matching(good, other.as_bytes(), &digest).is_err());
        assert!(matching(good, good, &"7".repeat(64)).is_err());
    }
}
