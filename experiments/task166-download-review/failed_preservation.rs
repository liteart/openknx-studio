// SPDX-License-Identifier: Apache-2.0
//! Preserve one failed comparison under the original lock. This never
//! acquires a live route or accepts an elapsed review as an operation.
#![forbid(unsafe_code)]
use super::super::super::preview;
use super::super::{
    PRIOR,
    archive::failed_store::{Attempt, Original},
    history, host_binding, identity, snapshot,
};
use super::{Evidence, Failure, Snapshot, Time, checked_hex, child, source};
use nix::{
    fcntl::AtFlags,
    sys::stat::fstatat,
    unistd::{getegid, geteuid},
};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fmt::Write, fs::File, path::Path};

const CLOSED: &str = "failed-diagnostic-closed.txt";
const SOURCE: Failure = Failure::Source;
const PRIOR_REFUSAL: Failure = Failure::Predecessor;
#[cfg(not(test))]
const CLOSED_PIN: &str = "e86795b0cf9ea0ce87909f3eddb998dffbb93f6d2a1ea2ef8c021df1b6a6c139";

#[derive(Debug, PartialEq, Eq)]
pub struct Receipt {
    pub files_sha256: String,
    pub evidence_sha256: String,
    pub closed_sha256: String,
}

fn stamp(parent: &File, name: &str, mode: u16) -> Result<Original, Failure> {
    let m = fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(|_| Failure::Conflict)?;
    if m.st_uid != geteuid().as_raw() || m.st_gid != getegid().as_raw() || m.st_mode != mode {
        return Err(Failure::Conflict);
    }
    Ok(Original {
        dev: m.st_dev as u64,
        ino: m.st_ino,
        changed: (m.st_ctime, m.st_ctime_nsec),
    })
}

// The retained transcript uses microsecond UTC for command exit files.
// Reject an unrepresentable instant. Order uses the full original stamps.
fn exit_time((seconds, nanos): Time) -> Result<String, Failure> {
    if !(0..1_000_000_000).contains(&nanos) {
        return Err(SOURCE);
    }
    let micros = (nanos + 500) / 1000;
    let seconds = u64::try_from(seconds)
        .ok()
        .and_then(|s| s.checked_add(u64::from(micros == 1_000_000)))
        .ok_or(SOURCE)?;
    let utc = preview::utc(seconds).map_err(|_| SOURCE)?;
    let prefix = utc.strip_suffix(" UTC").ok_or(SOURCE)?.replace(' ', "T");
    Ok(format!("{prefix}.{:06}+00:00", micros % 1_000_000))
}

fn closed_record(
    review: &Evidence,
    execution: &Original,
    socket: &Original,
) -> Result<Vec<u8>, Failure> {
    let r = &review.originals;
    if execution.changed < r[0].stamp.mtime
        || execution.changed > r[1].stamp.mtime
        || socket.changed < r[5].stamp.ctime
        || socket.changed > r[6].stamp.mtime
    {
        return Err(SOURCE);
    }
    let mut record = String::new();
    let hash = |s: &Snapshot| source::hex(&Sha256::digest(&s.bytes));
    for (name, output, error, status) in [
        ("publication", &r[1], &r[0], &r[2]),
        ("host-check", &r[4], &r[3], &r[5]),
        ("host-exchange", &review.copies[0], &r[8], &r[9]),
        ("operator-exchange", &review.copies[1], &r[6], &r[7]),
    ] {
        writeln!(
            record,
            "{name} {} {} {} {}",
            exit_time(status.stamp.mtime)?,
            hash(output),
            hash(error),
            hash(status)
        )
        .map_err(|_| SOURCE)?;
    }
    for (name, original, mode) in [
        (
            "replacement-execution",
            execution,
            nix::libc::S_IFDIR | 0o700,
        ),
        ("replacement.sock", socket, nix::libc::S_IFSOCK | 0o600),
    ] {
        let (s, ns) = original.changed;
        if s < 0 || !(0..1_000_000_000).contains(&ns) {
            return Err(SOURCE);
        }
        let changed = i128::from(s) * 1_000_000_000 + i128::from(ns);
        writeln!(
            record,
            "{name} {} {} {mode} {changed}",
            original.dev, original.ino
        )
        .map_err(|_| SOURCE)?;
    }
    Ok(record.into_bytes())
}

struct Request<'a> {
    parent: &'a File,
    directory: &'a Path,
    operator: &'a File,
    files: &'a str,
    evidence: &'a str,
    closed: &'a str,
}

impl Request<'_> {
    fn preserve(
        self,
        mut clock: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut(&[u8], &[u8]) -> Result<identity::Observed, Failure>,
        mut quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<Receipt, Failure> {
        let parent = self.parent;
        let lock = host_binding::existing_lock(parent).map_err(|_| PRIOR_REFUSAL)?;
        let previous = snapshot(parent, PRIOR).map_err(|_| PRIOR_REFUSAL)?;
        let uid = identity::operator(&previous).map_err(|_| PRIOR_REFUSAL)?;
        let mut last = clock()?;
        let closure = Snapshot::read_for(self.operator, CLOSED, 2048, uid).map_err(|_| SOURCE)?;
        if source::hex(&Sha256::digest(&closure.bytes)) != self.closed {
            return Err(SOURCE);
        }
        let retained = child(self.operator)?;
        let records = Evidence::load(self.operator, &retained, self.files, last, uid)?;
        let result = records.receipt();
        if result.evidence_sha256 != self.evidence {
            return Err(SOURCE);
        }
        let execution = stamp(parent, "replacement-execution", nix::libc::S_IFDIR | 0o700)?;
        let socket = stamp(parent, "replacement.sock", nix::libc::S_IFSOCK | 0o600)?;
        if closed_record(&records, &execution, &socket)? != closure.bytes {
            return Err(SOURCE);
        }
        let review = &records.review;
        let original = history(parent, review, last)?;
        let [_, _, selection, host] = review.protected();
        let mut validate = || {
            let now = clock()?;
            if now < last || now < review.input.expires_at_utc_seconds {
                return Err(Failure::Clock);
            }
            last = now;
            host_binding::same_lock(parent, &lock).map_err(|_| PRIOR_REFUSAL)?;
            let seen = observe(host, &previous)?;
            seen.check(
                host,
                &previous,
                Sha256::digest(selection).into(),
                review.input.property_plan_sha256,
                review.input.gateway,
            )
            .map_err(|_| Failure::Installation)?;
            if seen.uid != uid
                || snapshot(parent, PRIOR).map_err(|_| PRIOR_REFUSAL)? != previous
                || history(parent, review, now)? != original
            {
                return Err(PRIOR_REFUSAL);
            }
            records.recheck(self.operator, &retained)?;
            closure.recheck(self.operator).map_err(|_| SOURCE)?;
            host_binding::same_lock(parent, &lock).map_err(|_| PRIOR_REFUSAL)?;
            Ok(seen.acl)
        };
        let acl = validate()?;
        quiet()?;
        Attempt {
            parent,
            directory: self.directory,
            acl: &acl,
            execution,
            socket,
            files: review.protected(),
        }
        .preserve(|| validate().is_ok_and(|actual| actual == acl))?;
        // Once the protected names may have changed a missing confirmation
        // can never be turned into a clean refusal or a new attempt.
        quiet().map_err(|_| Failure::Uncertain)?;
        if !validate().is_ok_and(|actual| actual == acl) {
            return Err(Failure::Uncertain);
        }
        Ok(Receipt {
            files_sha256: result.files_sha256,
            evidence_sha256: result.evidence_sha256,
            closed_sha256: self.closed.to_owned(),
        })
    }
}

#[cfg(not(test))]
fn preserve(files: &str, evidence: &str, image: &str, code: &str) -> Result<Receipt, Failure> {
    use super::super::{Tool, clock, installed, operator_directory};
    const BAD: Failure = Failure::Installation;
    let (parent, id) = installed(Tool::FailedPreservation, image, code)?;
    let operator = operator_directory()?;
    let directory = Path::new(crate::macos_config::CONFIGURATION)
        .parent()
        .ok_or(BAD)?;
    let request = Request {
        parent: &parent,
        directory,
        operator: &operator,
        files,
        evidence,
        closed: CLOSED_PIN,
    };
    request.preserve(
        || clock().map_err(|_| Failure::Clock),
        |host, previous| {
            if installed(Tool::FailedPreservation, image, code)?.1 != id {
                return Err(BAD);
            }
            identity::installed(host, previous).map_err(|_| BAD)
        },
        || {
            for path in [
                "/Library/PrivilegedHelperTools/org.openknxstudio.operator",
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
            ] {
                crate::service_upgrade::no_open_service_image(path)
                    .map_err(|_| Failure::Conflict)?;
            }
            Ok(())
        },
    )
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    let [action, files, evidence, image, code] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if action != "--preserve-failed-diagnostic" {
        return Err(Failure::Arguments);
    }
    let files = checked_hex(files, 64)?;
    let evidence = checked_hex(evidence, 64)?;
    let image = checked_hex(image, 64)?;
    let cdhash = checked_hex(code, 40)?;
    if files == evidence || [files, evidence].contains(&image) {
        return Err(Failure::Arguments);
    }
    if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
        return Err(Failure::RootRequired);
    }
    #[cfg(not(test))]
    return preserve(files, evidence, image, cdhash);
    #[cfg(test)]
    {
        let _ = cdhash;
        Err(Failure::Installation)
    }
}

#[cfg(test)]
pub(crate) struct Fixture<'a> {
    pub(crate) store: &'a File,
    pub(crate) path: &'a Path,
    pub(crate) operator: &'a File,
    pub(crate) files: &'a str,
    pub(crate) evidence: &'a str,
    pub(crate) closed: &'a str,
}

#[cfg(test)]
impl Fixture<'_> {
    pub(crate) fn record(&self, now: u64) -> Result<Vec<u8>, Failure> {
        let held = child(self.operator)?;
        let records = Evidence::load(self.operator, &held, self.files, now, geteuid().as_raw())?;
        closed_record(
            &records,
            &stamp(
                self.store,
                "replacement-execution",
                nix::libc::S_IFDIR | 0o700,
            )?,
            &stamp(self.store, "replacement.sock", nix::libc::S_IFSOCK | 0o600)?,
        )
    }

    pub(crate) fn preserve(
        &self,
        clock: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut() -> Result<identity::Observed, Failure>,
        quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<Receipt, Failure> {
        let request = Request {
            parent: self.store,
            directory: self.path,
            operator: self.operator,
            files: self.files,
            evidence: self.evidence,
            closed: self.closed,
        };
        request.preserve(clock, |_, _| observe(), quiet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closure_uses_a_fixed_utc_precision_and_rejects_invalid_timestamps() {
        assert_eq!(
            exit_time((0, 23_456_788)).unwrap(),
            "1970-01-01T00:00:00.023457+00:00"
        );
        assert_eq!(
            exit_time((86_399, 999_999_500)).unwrap(),
            "1970-01-02T00:00:00.000000+00:00"
        );
        for t in [(-1, 0), (0, 1_000_000_000), (0, -1), (i64::MAX, 0)] {
            assert_eq!(exit_time(t), Err(SOURCE));
        }
    }
}
