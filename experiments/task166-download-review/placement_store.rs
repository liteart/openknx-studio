// SPDX-License-Identifier: Apache-2.0
//! Fixed descriptor-relative placement. No cleanup, repair or activation.
#![forbid(unsafe_code)]
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::{Mode, fchmod, mkdirat},
    unistd::geteuid,
};
use std::{
    fs::File,
    os::unix::fs::{FileExt, MetadataExt},
};

const NAMES: [&str; 4] = [
    "replacement.knxprod",
    "replacement-material.json",
    "replacement-selection.json",
    "replacement-host.json",
];
const STAGING: &str = "replacement-execution.staging";
const DESTINATION: &str = "replacement-execution";
const FENCES: [&str; 2] = ["replacement.sock", "activation.pending"];

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Failure {
    Refused,
    Partial,
    Uncertain,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    identity: (u64, u64),
    length: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

fn stamp(file: &File, mode: u32, directory: bool) -> Result<Stamp, ()> {
    let m = file.metadata().map_err(|_| ())?;
    if m.uid() != geteuid().as_raw()
        || m.mode() & 0o7777 != mode
        || if directory {
            !m.is_dir() || m.nlink() == 0
        } else {
            !m.is_file() || m.nlink() != 1
        }
    {
        return Err(());
    }
    crate::macos_config::no_granting_acl(file).map_err(|_| ())?;
    Ok(Stamp {
        identity: (m.dev(), m.ino()),
        length: m.len(),
        modified: (m.mtime(), m.mtime_nsec()),
        changed: (m.ctime(), m.ctime_nsec()),
    })
}

fn open(parent: &File, name: &str, directory: bool) -> Result<File, ()> {
    let mut flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
    if directory {
        flags |= OFlag::O_DIRECTORY;
    }
    openat(parent, name, flags, Mode::empty())
        .map(File::from)
        .map_err(|_| ())
}

fn absent(parent: &File, name: &str) -> Result<(), ()> {
    match rustix::fs::statat(parent, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW) {
        Err(rustix::io::Errno::NOENT) => Ok(()),
        _ => Err(()),
    }
}

fn empty(file: &File) -> Result<(), ()> {
    let mut entries = rustix::fs::Dir::read_from(file).map_err(|_| ())?;
    for _ in 0..3 {
        match entries.read() {
            None => return Ok(()),
            Some(Ok(entry)) if matches!(entry.file_name().to_bytes(), b"." | b"..") => {}
            _ => return Err(()),
        }
    }
    Err(())
}

struct Owned {
    file: File,
    stamp: Stamp,
    length: usize,
}
struct State<'a> {
    parent: &'a File,
    parent_identity: (u64, u64),
    staging: File,
    staging_stamp: Stamp,
    owned: Vec<Owned>,
    committed: bool,
}

impl State<'_> {
    fn check(&self, files: [&[u8]; 4], recheck: &mut impl FnMut() -> bool) -> Result<(), ()> {
        if !recheck() || stamp(self.parent, 0o711, true)?.identity != self.parent_identity {
            return Err(());
        }
        for name in FENCES {
            absent(self.parent, name)?;
        }
        let (present, missing) = if self.committed {
            (DESTINATION, STAGING)
        } else {
            (STAGING, DESTINATION)
        };
        absent(self.parent, missing)?;
        let named = open(self.parent, present, true)?;
        if stamp(&self.staging, 0o700, true)? != self.staging_stamp
            || stamp(&named, 0o700, true)? != self.staging_stamp
        {
            return Err(());
        }
        empty(&self.staging)?;
        for (index, held) in self.owned.iter().enumerate() {
            let reopened = open(self.parent, NAMES[index], false)?;
            if stamp(&held.file, 0o600, false)? != held.stamp
                || stamp(&reopened, 0o600, false)? != held.stamp
                || held.stamp.length != held.length as u64
            {
                return Err(());
            }
            let mut buffer = [0; 4096];
            for (block, bytes) in files[index][..held.length].chunks(4096).enumerate() {
                reopened
                    .read_exact_at(&mut buffer[..bytes.len()], (block * 4096) as u64)
                    .map_err(|_| ())?;
                if &buffer[..bytes.len()] != bytes {
                    return Err(());
                }
            }
            if stamp(&reopened, 0o600, false)? != held.stamp
                || stamp(&held.file, 0o600, false)? != held.stamp
            {
                return Err(());
            }
        }
        for name in &NAMES[self.owned.len()..] {
            absent(self.parent, name)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Point {
    Staging,
    Create(usize),
    Write(usize),
    FileSync(usize),
    ParentSync(usize),
    Commit,
    Committed,
    FinalSync,
}

pub(super) fn publish(
    parent: &File,
    files: [&[u8]; 4],
    recheck: impl FnMut() -> bool,
) -> Result<(), Failure> {
    publish_with(parent, files, recheck, |_| true)
}

fn publish_with(
    parent: &File,
    files: [&[u8]; 4],
    mut recheck: impl FnMut() -> bool,
    mut fault: impl FnMut(Point) -> bool,
) -> Result<(), Failure> {
    if files[0].len() != 601_604
        || files[1..]
            .iter()
            .any(|bytes| bytes.is_empty() || bytes.len() > 16_384)
    {
        return Err(Failure::Refused);
    }
    let preflight = || -> Result<(u64, u64), ()> {
        let identity = stamp(parent, 0o711, true)?.identity;
        for name in NAMES
            .into_iter()
            .chain(FENCES)
            .chain([STAGING, DESTINATION])
        {
            absent(parent, name)?;
        }
        Ok(identity)
    };
    if !recheck() {
        return Err(Failure::Refused);
    }
    let identity = preflight().map_err(|_| Failure::Refused)?;
    if !recheck() || preflight().map_err(|_| Failure::Refused)? != identity {
        return Err(Failure::Refused);
    }
    mkdirat(parent, STAGING, Mode::S_IRWXU).map_err(|_| Failure::Refused)?;
    // Every later failure retains a blocker. The caller must never retry.
    let mut phase = Failure::Partial;
    let result = (|| -> Result<(), ()> {
        let staging = open(parent, STAGING, true)?;
        fchmod(&staging, Mode::S_IRWXU).map_err(|_| ())?;
        let staging_stamp = stamp(&staging, 0o700, true)?;
        empty(&staging)?;
        let mut state = State {
            parent,
            parent_identity: identity,
            staging,
            staging_stamp,
            owned: Vec::with_capacity(4),
            committed: false,
        };
        if !fault(Point::Staging) {
            return Err(());
        }
        state.check(files, &mut recheck)?;
        state
            .staging
            .sync_all()
            .and_then(|_| parent.sync_all())
            .map_err(|_| ())?;
        state.check(files, &mut recheck)?;
        for (index, bytes) in files.iter().enumerate() {
            state.check(files, &mut recheck)?;
            if !fault(Point::Create(index)) {
                return Err(());
            }
            let file = File::from(
                openat(
                    parent,
                    NAMES[index],
                    OFlag::O_RDWR
                        | OFlag::O_CREAT
                        | OFlag::O_EXCL
                        | OFlag::O_NOFOLLOW
                        | OFlag::O_CLOEXEC
                        | OFlag::O_NONBLOCK,
                    Mode::S_IRUSR | Mode::S_IWUSR,
                )
                .map_err(|_| ())?,
            );
            fchmod(&file, Mode::S_IRUSR | Mode::S_IWUSR).map_err(|_| ())?;
            let initial = stamp(&file, 0o600, false)?;
            if initial.length != 0 {
                return Err(());
            }
            state.owned.push(Owned {
                file,
                stamp: initial,
                length: 0,
            });
            state.check(files, &mut recheck)?;
            if !fault(Point::Write(index)) {
                return Err(());
            }
            state.owned[index]
                .file
                .write_all_at(bytes, 0)
                .map_err(|_| ())?;
            state.owned[index].stamp = stamp(&state.owned[index].file, 0o600, false)?;
            state.owned[index].length = bytes.len();
            state.check(files, &mut recheck)?;
            if !fault(Point::FileSync(index)) {
                return Err(());
            }
            state.owned[index].file.sync_all().map_err(|_| ())?;
            state.check(files, &mut recheck)?;
            if !fault(Point::ParentSync(index)) {
                return Err(());
            }
            parent.sync_all().map_err(|_| ())?;
            state.check(files, &mut recheck)?;
        }
        state.check(files, &mut recheck)?;
        if !fault(Point::Commit) {
            return Err(());
        }
        // Recheck after a fault-injection boundary too. Production uses no
        // hook, and the no-replace syscall independently prevents clobbering.
        state.check(files, &mut recheck)?;
        rustix::fs::renameat_with(
            parent,
            STAGING,
            parent,
            DESTINATION,
            rustix::fs::RenameFlags::NOREPLACE,
        )
        .map_err(|_| ())?;
        phase = Failure::Uncertain;
        state.committed = true;
        let published = stamp(&state.staging, 0o700, true)?;
        if published.identity != state.staging_stamp.identity {
            return Err(());
        }
        state.staging_stamp = published;
        if !fault(Point::Committed) {
            return Err(());
        }
        state.check(files, &mut recheck)?;
        if !fault(Point::FinalSync) {
            return Err(());
        }
        parent.sync_all().map_err(|_| ())?;
        state.check(files, &mut recheck)?;
        if !recheck() {
            return Err(());
        }
        Ok(())
    })();
    result.map_err(|_| phase)
}

#[cfg(test)]
#[path = "placement_store_tests.rs"]
mod tests;
