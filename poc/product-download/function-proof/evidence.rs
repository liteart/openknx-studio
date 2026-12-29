// SPDX-License-Identifier: Apache-2.0
//! Bounded descriptor-relative files for the two independent observations.
use super::{INPUT, MAX_INPUT, MAX_LINE, REPORT};
use nix::{
    fcntl::{OFlag, open, openat},
    sys::stat::Mode,
    unistd::geteuid,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Refused;
pub(crate) type Check<T> = Result<T, Refused>;

pub(crate) fn digest(value: &str) -> bool {
    value.len() == 64
        && value.bytes().any(|b| b != b'0')
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

pub(crate) fn hash(data: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(64);
    for byte in Sha256::digest(data) {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

pub(crate) fn wall() -> Check<Duration> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Refused)
}

// Inspect the open descriptor, including inherited macOS grants. Follow
// Task-153's native-ID policy without resolving names or reopening paths.
fn private_acl(file: &File) -> Check<()> {
    use exacl::{AclEntryKind, AclOption, getfacl};
    use std::os::fd::AsFd;
    let entries = getfacl(file.as_fd(), Some(AclOption::NATIVE_ID)).map_err(|_| Refused)?;
    if entries.len() > 32
        || entries.iter().any(|entry| {
            entry.allow || !matches!(entry.kind, AclEntryKind::User | AclEntryKind::Group)
        })
    {
        return Err(Refused);
    }
    Ok(())
}

pub(crate) fn directory() -> Check<File> {
    let file = File::from(
        open(
            ".",
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_DIRECTORY,
            Mode::empty(),
        )
        .map_err(|_| Refused)?,
    );
    check_parent(&file)?;
    Ok(file)
}

pub(crate) fn check_parent(file: &File) -> Check<()> {
    let m = file.metadata().map_err(|_| Refused)?;
    if geteuid().as_raw() == 0
        || !m.is_dir()
        || m.uid() != geteuid().as_raw()
        || m.mode() & 0o7777 != 0o700
    {
        return Err(Refused);
    }
    private_acl(file)
}

fn stamp(file: &File) -> Check<(u64, u64, u64, i64, i64, i64, i64)> {
    let m = file.metadata().map_err(|_| Refused)?;
    if !m.is_file() || m.nlink() != 1 || m.mode() & 0o7777 != 0o600 || m.uid() != geteuid().as_raw()
    {
        return Err(Refused);
    }
    private_acl(file)?;
    Ok((
        m.dev(),
        m.ino(),
        m.len(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
    ))
}

pub(crate) fn snapshot(parent: &File) -> Check<Vec<u8>> {
    read_private(parent, INPUT, MAX_INPUT)
}
pub(crate) fn read_private(parent: &File, name: &str, maximum: u64) -> Check<Vec<u8>> {
    check_parent(parent)?;
    let file = File::from(
        openat(
            parent,
            name,
            OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| Refused)?,
    );
    let before = stamp(&file)?;
    if before.2 > maximum {
        return Err(Refused);
    }
    let mut bytes = Vec::new();
    (&file)
        .take(maximum + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Refused)?;
    if stamp(&file)? != before || bytes.len() as u64 != before.2 {
        return Err(Refused);
    }
    Ok(bytes)
}

pub(crate) fn reserve(parent: &File) -> Check<File> {
    check_parent(parent)?;
    let file = File::from(
        openat(
            parent,
            REPORT,
            OFlag::O_WRONLY
                | OFlag::O_APPEND
                | OFlag::O_CREAT
                | OFlag::O_EXCL
                | OFlag::O_NOFOLLOW
                | OFlag::O_CLOEXEC,
            Mode::S_IRUSR | Mode::S_IWUSR,
        )
        .map_err(|_| Refused)?,
    );
    stamp(&file)?;
    Ok(file)
}

pub(crate) fn record(
    parent: &File,
    file: &mut File,
    prefix: &[u8],
    record: Value,
) -> Check<Vec<u8>> {
    let mut line = serde_json::to_vec(&record).map_err(|_| Refused)?;
    line.push(b'\n');
    if line.len() > MAX_LINE || prefix.len() > MAX_LINE {
        return Err(Refused);
    }
    let initial = stamp(file)?;
    let current = |expected: &[u8]| {
        check_parent(parent)?;
        let leaf = File::from(
            openat(
                parent,
                REPORT,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Refused)?,
        );
        let before = stamp(&leaf)?;
        let mut bytes = Vec::new();
        (&leaf)
            .take(expected.len() as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Refused)?;
        if bytes != expected || before != stamp(&leaf)? {
            return Err(Refused);
        }
        Ok(before)
    };
    if current(prefix)? != initial {
        return Err(Refused);
    }
    file.write_all(&line)
        .and_then(|_| file.sync_all())
        .and_then(|_| parent.sync_all())
        .map_err(|_| Refused)?;
    let written = stamp(file)?;
    let full = [prefix, line.as_slice()].concat();
    if written.2 != full.len() as u64 || current(&full)? != written {
        return Err(Refused);
    }
    Ok(full)
}
