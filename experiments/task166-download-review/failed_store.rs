// SPDX-License-Identifier: Apache-2.0
//! Preserve one exact incident set. No unlink, rollback, repair or service action.
#![forbid(unsafe_code)]
use super::super::Failure;
use super::socket;
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::Mode,
    unistd::{getegid, geteuid},
};
use std::{
    fs::File,
    os::unix::fs::{FileExt, MetadataExt},
    path::Path,
};

const FILES: [&str; 4] = [
    "replacement.knxprod",
    "replacement-material.json",
    "replacement-selection.json",
    "replacement-host.json",
];
const PRIOR: [&str; 5] = [
    "config.json",
    "service-manifest.json",
    "write-plan.json",
    "verified-assertion.json",
    "enrollment.lock",
];
const JOURNAL: &str = "execution";
const EXECUTION: &str = "replacement-execution";
const STAGING: &str = "replacement-execution.staging";
const ARCHIVE: &str = "replacement-failed";
const SOCKET: &str = "replacement.sock";
const CHECKED_ARCHIVE: &str = "replacement-checked";
const CHECKED_SOCKET: &str = "replacement-diagnostic.sock";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) struct Original {
    pub(in super::super) dev: u64,
    pub(in super::super) ino: u64,
    pub(in super::super) changed: (i64, i64),
}

pub(in super::super) struct Attempt<'a> {
    pub(in super::super) parent: &'a File,
    pub(in super::super) directory: &'a Path,
    pub(in super::super) acl: &'a str,
    pub(in super::super) execution: Original,
    pub(in super::super) socket: Original,
    pub(in super::super) files: [&'a [u8]; 4],
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Stamp {
    original: Original,
    length: u64,
    modified: (i64, i64),
}

fn stamp(file: &File, directory: bool) -> Result<Stamp, ()> {
    let m = file.metadata().map_err(|_| ())?;
    if m.uid() != geteuid().as_raw()
        || m.gid() != getegid().as_raw()
        || m.mode() & 0o7777 != if directory { 0o700 } else { 0o600 }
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
        original: Original {
            dev: m.dev(),
            ino: m.ino(),
            changed: (m.ctime(), m.ctime_nsec()),
        },
        length: m.len(),
        modified: (m.mtime(), m.mtime_nsec()),
    })
}

fn open(parent: &File, name: &str, directory: bool) -> Result<File, ()> {
    let mut flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC;
    if directory {
        flags |= OFlag::O_DIRECTORY;
    }
    openat(parent, name, flags, Mode::empty())
        .map(File::from)
        .map_err(|_| ())
}

fn listing(parent: &File, expected: &[&str]) -> Result<(), ()> {
    let mut entries = rustix::fs::Dir::read_from(parent).map_err(|_| ())?;
    let mut names = std::collections::BTreeSet::new();
    // At most thirteen names plus dot entries. Hidden and non-UTF8 names count.
    for _ in 0..16 {
        match entries.read() {
            None => {
                let expected: std::collections::BTreeSet<_> = expected
                    .iter()
                    .map(|name| name.as_bytes().to_vec())
                    .collect();
                return (names == expected).then_some(()).ok_or(());
            }
            Some(Ok(entry)) => {
                let name = entry.file_name().to_bytes();
                if !matches!(name, b"." | b"..") && !names.insert(name.to_vec()) {
                    return Err(());
                }
            }
            _ => return Err(()),
        }
    }
    Err(())
}

fn bytes(file: &File, expected: &[u8]) -> Result<(), ()> {
    let mut buffer = [0; 4096];
    for (index, chunk) in expected.chunks(4096).enumerate() {
        file.read_exact_at(&mut buffer[..chunk.len()], (index * 4096) as u64)
            .map_err(|_| ())?;
        if &buffer[..chunk.len()] != chunk {
            return Err(());
        }
    }
    Ok(())
}

struct Leaf {
    file: File,
    stamp: Stamp,
}

#[derive(Clone, Copy)]
enum Preservation {
    Failed,
    Checked(Original),
}

impl Preservation {
    fn socket(self) -> &'static str {
        match self {
            Self::Failed => SOCKET,
            Self::Checked(_) => CHECKED_SOCKET,
        }
    }

    fn archive(self) -> &'static str {
        match self {
            Self::Failed => ARCHIVE,
            Self::Checked(_) => CHECKED_ARCHIVE,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Location {
    Original,
    Staging,
    Archive,
}
impl Location {
    fn name(self, preservation: Preservation) -> &'static str {
        match self {
            Self::Original => EXECUTION,
            Self::Staging => STAGING,
            Self::Archive => preservation.archive(),
        }
    }
}

struct State<'a, 'b> {
    attempt: &'a Attempt<'b>,
    parent: (u64, u64),
    directory: File,
    directory_stamp: Stamp,
    leaves: Vec<Leaf>,
    prior: Vec<Leaf>,
    journal: Leaf,
    prior_failed: Option<Leaf>,
    preservation: Preservation,
    socket: socket::Stamp,
    location: Location,
    moved: usize,
    socket_moved: bool,
}

impl State<'_, '_> {
    fn check(&self, recheck: &mut impl FnMut() -> bool) -> Result<(), ()> {
        let a = self.attempt;
        if !recheck()
            || socket::parent_identity(a.parent, a.directory)? != self.parent
            || a.parent.metadata().map_err(|_| ())?.gid() != getegid().as_raw()
        {
            return Err(());
        }
        let mut root = PRIOR.to_vec();
        root.push(JOURNAL);
        root.push(self.location.name(self.preservation));
        if self.prior_failed.is_some() {
            root.push(ARCHIVE);
        }
        root.extend_from_slice(&FILES[self.moved..]);
        if !self.socket_moved {
            root.push(self.preservation.socket());
        }
        // There was no property endpoint in this incident. Any other
        // name, including a new operator.sock, stops the transition.
        listing(a.parent, &root)?;
        // Pin only the earlier archive's metadata. Its contents stay unopened.
        if let Some(prior_failed) = &self.prior_failed {
            let named = open(a.parent, ARCHIVE, true)?;
            if stamp(&prior_failed.file, true)? != prior_failed.stamp
                || stamp(&named, true)? != prior_failed.stamp
            {
                return Err(());
            }
        }
        // history() validates the six restored records on each pass.
        // Also pin their original directory across every move and sync.
        let journal = open(a.parent, JOURNAL, true)?;
        if stamp(&self.journal.file, true)? != self.journal.stamp
            || stamp(&journal, true)? != self.journal.stamp
        {
            return Err(());
        }
        let named = open(a.parent, self.location.name(self.preservation), true)?;
        if stamp(&self.directory, true)? != self.directory_stamp
            || stamp(&named, true)? != self.directory_stamp
        {
            return Err(());
        }
        let mut contents = FILES[..self.moved].to_vec();
        if self.socket_moved {
            contents.push(self.preservation.socket());
        }
        listing(&self.directory, &contents)?;
        for (index, leaf) in self.leaves.iter().enumerate() {
            let parent = if index < self.moved {
                &self.directory
            } else {
                a.parent
            };
            let named = open(parent, FILES[index], false)?;
            if stamp(&leaf.file, false)? != leaf.stamp || stamp(&named, false)? != leaf.stamp {
                return Err(());
            }
            bytes(&named, a.files[index])?;
            if stamp(&leaf.file, false)? != leaf.stamp || stamp(&named, false)? != leaf.stamp {
                return Err(());
            }
        }
        for (name, leaf) in PRIOR.into_iter().zip(&self.prior) {
            let named = open(a.parent, name, false)?;
            if stamp(&leaf.file, false)? != leaf.stamp || stamp(&named, false)? != leaf.stamp {
                return Err(());
            }
        }
        let (parent, path) = if self.socket_moved {
            (
                &self.directory,
                a.directory.join(self.location.name(self.preservation)),
            )
        } else {
            (a.parent, a.directory.to_path_buf())
        };
        if socket::socket_stamp(parent, &path, self.preservation.socket(), a.acl)? != self.socket
            || socket::parent_identity(a.parent, a.directory)? != self.parent
        {
            return Err(());
        }
        Ok(())
    }

    fn refresh_directory(&mut self) -> Result<(), ()> {
        let next = stamp(&self.directory, true)?;
        if (next.original.dev, next.original.ino)
            != (
                self.directory_stamp.original.dev,
                self.directory_stamp.original.ino,
            )
            || next.original.changed < self.directory_stamp.original.changed
        {
            return Err(());
        }
        self.directory_stamp = next;
        Ok(())
    }

    fn sync(
        &self,
        step: usize,
        recheck: &mut impl FnMut() -> bool,
        fault: &mut impl FnMut(Point) -> bool,
    ) -> Result<(), ()> {
        for (index, directory) in [&self.directory, self.attempt.parent]
            .into_iter()
            .enumerate()
        {
            if !fault(Point::Sync(step, index)) {
                return Err(());
            }
            directory.sync_all().map_err(|_| ())?;
            self.check(recheck)?;
            if !fault(Point::Synced(step, index)) {
                return Err(());
            }
            self.check(recheck)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Point {
    Probed,
    Move(usize),
    Moved(usize),
    Sync(usize, usize),
    Synced(usize, usize),
}

impl Attempt<'_> {
    pub(in super::super) fn preserve(&self, recheck: impl FnMut() -> bool) -> Result<(), Failure> {
        self.preserve_with(recheck, |_| true)
    }

    pub(in super::super) fn preserve_checked(
        &self,
        prior_failed: Original,
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::Checked(prior_failed),
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    fn preserve_with(
        &self,
        recheck: impl FnMut() -> bool,
        fault: impl FnMut(Point) -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(Preservation::Failed, || true, recheck, || true, fault)
    }

    fn preserve_mode(
        &self,
        preservation: Preservation,
        initial: impl FnOnce() -> bool,
        mut recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
        mut fault: impl FnMut(Point) -> bool,
    ) -> Result<(), Failure> {
        let mut phase = Failure::Conflict;
        let result = (|| -> Result<(), ()> {
            let socket_name = preservation.socket();
            let archive_name = preservation.archive();
            if self.files[0].len() != 601_604
                || self.files[1..]
                    .iter()
                    .any(|file| file.is_empty() || file.len() > 16_384)
            {
                return Err(());
            }
            // Qualify every future Unix socket pathname before the first move.
            for path in [
                self.directory.join(socket_name),
                self.directory.join(STAGING).join(socket_name),
                self.directory.join(archive_name).join(socket_name),
            ] {
                socket2::SockAddr::unix(path).map_err(|_| ())?;
            }
            if !recheck() {
                return Err(());
            }
            let parent = socket::parent_identity(self.parent, self.directory)?;
            let prior_failed = match preservation {
                Preservation::Failed => None,
                Preservation::Checked(original) => {
                    let file = open(self.parent, ARCHIVE, true)?;
                    let stamp = stamp(&file, true)?;
                    if stamp.original != original || original.dev != parent.0 {
                        return Err(());
                    }
                    Some(Leaf { file, stamp })
                }
            };
            let directory = open(self.parent, EXECUTION, true)?;
            let directory_stamp = stamp(&directory, true)?;
            if directory_stamp.original != self.execution || self.execution.dev != parent.0 {
                return Err(());
            }
            let leaves = FILES
                .into_iter()
                .enumerate()
                .map(|(index, name)| {
                    let file = open(self.parent, name, false)?;
                    let stamp = stamp(&file, false)?;
                    if stamp.original.dev != parent.0
                        || stamp.length != self.files[index].len() as u64
                    {
                        return Err(());
                    }
                    Ok(Leaf { file, stamp })
                })
                .collect::<Result<Vec<_>, ()>>()?;
            let prior = PRIOR
                .into_iter()
                .map(|name| {
                    let file = open(self.parent, name, false)?;
                    let stamp = stamp(&file, false)?;
                    if stamp.original.dev != parent.0
                        || (name == "enrollment.lock" && stamp.length != 0)
                    {
                        return Err(());
                    }
                    Ok(Leaf { file, stamp })
                })
                .collect::<Result<Vec<_>, ()>>()?;
            let file = open(self.parent, JOURNAL, true)?;
            let journal_stamp = stamp(&file, true)?;
            if journal_stamp.original.dev != parent.0 {
                return Err(());
            }
            let journal = Leaf {
                file,
                stamp: journal_stamp,
            };
            let socket = socket::socket_stamp(self.parent, self.directory, socket_name, self.acl)?;
            if (Original {
                dev: socket.dev,
                ino: socket.ino,
                changed: socket.changed,
            }) != self.socket
                || socket.dev != parent.0
            {
                return Err(());
            }
            let mut state = State {
                attempt: self,
                parent,
                directory,
                directory_stamp,
                leaves,
                prior,
                journal,
                prior_failed,
                preservation,
                socket,
                location: Location::Original,
                moved: 0,
                socket_moved: false,
            };
            state.check(&mut recheck)?;
            if !initial() {
                return Err(());
            }
            state.check(&mut recheck)?;
            socket::inactive(&self.directory.join(socket_name))?;
            if !fault(Point::Probed) {
                return Err(());
            }
            state.check(&mut recheck)?;
            if !fault(Point::Move(0)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            // A failed rename may be ambiguous; retain that uncertainty too.
            phase = Failure::Uncertain;
            rustix::fs::renameat_with(
                self.parent,
                EXECUTION,
                self.parent,
                STAGING,
                rustix::fs::RenameFlags::NOREPLACE,
            )
            .map_err(|_| ())?;
            state.location = Location::Staging;
            state.refresh_directory()?;
            if !fault(Point::Moved(0)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            state.sync(0, &mut recheck, &mut fault)?;
            for (index, name) in FILES.into_iter().enumerate() {
                let step = index + 1;
                state.check(&mut recheck)?;
                if !fault(Point::Move(step)) {
                    return Err(());
                }
                state.check(&mut recheck)?;
                rustix::fs::renameat_with(
                    self.parent,
                    name,
                    &state.directory,
                    name,
                    rustix::fs::RenameFlags::NOREPLACE,
                )
                .map_err(|_| ())?;
                let old = state.leaves[index].stamp;
                let next = stamp(&state.leaves[index].file, false)?;
                if next.original.dev != old.original.dev
                    || next.original.ino != old.original.ino
                    || next.length != old.length
                    || next.modified != old.modified
                    || next.original.changed < old.original.changed
                {
                    return Err(());
                }
                state.leaves[index].stamp = next;
                state.moved = step;
                state.refresh_directory()?;
                if !fault(Point::Moved(step)) {
                    return Err(());
                }
                state.check(&mut recheck)?;
                state.sync(step, &mut recheck, &mut fault)?;
            }
            state.check(&mut recheck)?;
            if !fault(Point::Move(5)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            rustix::fs::renameat_with(
                self.parent,
                socket_name,
                &state.directory,
                socket_name,
                rustix::fs::RenameFlags::NOREPLACE,
            )
            .map_err(|_| ())?;
            state.socket_moved = true;
            let moved = socket::socket_stamp(
                &state.directory,
                &self.directory.join(STAGING),
                socket_name,
                self.acl,
            )?;
            if (moved.dev, moved.ino) != (state.socket.dev, state.socket.ino)
                || moved.changed < state.socket.changed
            {
                return Err(());
            }
            state.socket = moved;
            state.refresh_directory()?;
            if !fault(Point::Moved(5)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            state.sync(5, &mut recheck, &mut fault)?;
            state.check(&mut recheck)?;
            if !fault(Point::Move(6)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            rustix::fs::renameat_with(
                self.parent,
                STAGING,
                self.parent,
                archive_name,
                rustix::fs::RenameFlags::NOREPLACE,
            )
            .map_err(|_| ())?;
            state.location = Location::Archive;
            state.refresh_directory()?;
            if !fault(Point::Moved(6)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            state.sync(6, &mut recheck, &mut fault)?;
            socket::inactive(&self.directory.join(archive_name).join(socket_name))?;
            // Keep the original descriptors across the final process
            // observation. A substitution during it invalidates success.
            if !confirm() {
                return Err(());
            }
            state.check(&mut recheck)?;
            Ok(())
        })();
        result.map_err(|_| phase)
    }
}

#[cfg(test)]
#[path = "failed_store_tests.rs"]
mod tests;
