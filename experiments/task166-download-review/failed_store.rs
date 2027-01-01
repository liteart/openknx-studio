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
const STOPPED_ARCHIVE: &str = "replacement-stopped";
const INTERRUPTED_ARCHIVE: &str = "replacement-interrupted";
const REFUSED_CONTROL_ARCHIVE: &str = "replacement-refused-control";
const STOPPED_FILES: [&str; 2] = ["replacement-assertion.json", "download-steps.jsonl"];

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
    // The fixed profile supplies every name. Allow both dot entries and EOF.
    // Hidden and non-UTF8 names count against the same bound.
    for _ in 0..expected.len() + 3 {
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
enum Preservation<'a> {
    Failed,
    Checked(Original),
    Unused([Original; 5]),
    Stopped {
        archives: [Original; 2],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
    Interrupted {
        archives: [Original; 3],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
    RefusedRestart {
        archives: [Original; 7],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
    RestartTimeout {
        archives: [Original; 8],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
    RestartUncertain {
        archives: [Original; 6],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
    RefusedControl {
        archives: [Original; 4],
        diagnostic: Original,
        files: [&'a [u8]; 2],
    },
}

impl Preservation<'_> {
    fn sockets(self) -> &'static [&'static str] {
        match self {
            Self::Failed | Self::Unused(_) => &[SOCKET],
            Self::Checked(_) => &[CHECKED_SOCKET],
            Self::Stopped { .. }
            | Self::Interrupted { .. }
            | Self::RefusedControl { .. }
            | Self::RefusedRestart { .. }
            | Self::RestartTimeout { .. }
            | Self::RestartUncertain { .. } => &[SOCKET, CHECKED_SOCKET],
        }
    }

    fn execution_files(self) -> &'static [&'static str] {
        match self {
            Self::Stopped { .. }
            | Self::Interrupted { .. }
            | Self::RefusedControl { .. }
            | Self::RefusedRestart { .. }
            | Self::RestartTimeout { .. }
            | Self::RestartUncertain { .. } => &STOPPED_FILES,
            _ => &[],
        }
    }

    fn archive(self) -> &'static str {
        match self {
            Self::Failed => ARCHIVE,
            Self::Unused(_) => "replacement-unused",
            Self::Checked(_) => CHECKED_ARCHIVE,
            Self::Stopped { .. } => STOPPED_ARCHIVE,
            Self::Interrupted { .. } => INTERRUPTED_ARCHIVE,
            Self::RefusedControl { .. } => REFUSED_CONTROL_ARCHIVE,
            Self::RestartUncertain { .. } => "replacement-restart-uncertain",
            Self::RefusedRestart { .. } => "replacement-refused-restart",
            Self::RestartTimeout { .. } => "replacement-restart-timeout",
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
    fn name(self, preservation: Preservation<'_>) -> &'static str {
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
    archives: Vec<(&'static str, Leaf)>,
    execution_leaves: Vec<Leaf>,
    preservation: Preservation<'b>,
    sockets: Vec<socket::Stamp>,
    location: Location,
    moved: usize,
    sockets_moved: usize,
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
        root.extend(self.archives.iter().map(|(name, _)| *name));
        root.extend_from_slice(&FILES[self.moved..]);
        root.extend_from_slice(&self.preservation.sockets()[self.sockets_moved..]);
        // There was no property endpoint in this incident. Any other
        // name, including a new operator.sock, stops the transition.
        listing(a.parent, &root)?;
        // Pin only the earlier archive's metadata. Its contents stay unopened.
        for (name, archive) in &self.archives {
            let named = open(a.parent, name, true)?;
            if stamp(&archive.file, true)? != archive.stamp || stamp(&named, true)? != archive.stamp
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
        contents.extend_from_slice(self.preservation.execution_files());
        contents.extend_from_slice(&self.preservation.sockets()[..self.sockets_moved]);
        listing(&self.directory, &contents)?;
        if let Preservation::Stopped { files, .. }
        | Preservation::Interrupted { files, .. }
        | Preservation::RefusedControl { files, .. }
        | Preservation::RefusedRestart { files, .. }
        | Preservation::RestartTimeout { files, .. }
        | Preservation::RestartUncertain { files, .. } = self.preservation
        {
            for ((name, expected), leaf) in STOPPED_FILES
                .into_iter()
                .zip(files)
                .zip(&self.execution_leaves)
            {
                let named = open(&self.directory, name, false)?;
                if stamp(&leaf.file, false)? != leaf.stamp || stamp(&named, false)? != leaf.stamp {
                    return Err(());
                }
                bytes(&named, expected)?;
                if stamp(&leaf.file, false)? != leaf.stamp || stamp(&named, false)? != leaf.stamp {
                    return Err(());
                }
            }
        }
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
        for (index, name) in self.preservation.sockets().iter().enumerate() {
            let (parent, path) = if index < self.sockets_moved {
                (
                    &self.directory,
                    a.directory.join(self.location.name(self.preservation)),
                )
            } else {
                (a.parent, a.directory.to_path_buf())
            };
            if socket::socket_stamp(parent, &path, name, a.acl)? != self.sockets[index] {
                return Err(());
            }
        }
        if socket::parent_identity(a.parent, a.directory)? != self.parent {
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

    pub(in super::super) fn preserve_unused(
        &self,
        archives: [Original; 5],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::Unused(archives),
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    // The separate caller is integrated only after this store proof.
    #[allow(dead_code)]
    pub(in super::super) fn preserve_stopped(
        &self,
        prior_archives: [Original; 2],
        diagnostic_socket: Original,
        execution_files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::Stopped {
                archives: prior_archives,
                diagnostic: diagnostic_socket,
                files: execution_files,
            },
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    // Journal classification and reconciliation belong to the separate caller.
    #[allow(dead_code)]
    pub(in super::super) fn preserve_interrupted(
        &self,
        prior_archives: [Original; 3],
        diagnostic_socket: Original,
        execution_files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::Interrupted {
                archives: prior_archives,
                diagnostic: diagnostic_socket,
                files: execution_files,
            },
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    pub(in super::super) fn preserve_refused_control(
        &self,
        prior_archives: [Original; 4],
        diagnostic_socket: Original,
        execution_files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::RefusedControl {
                archives: prior_archives,
                diagnostic: diagnostic_socket,
                files: execution_files,
            },
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    pub(in super::super) fn preserve_restart_uncertain(
        &self,
        archives: [Original; 6],
        diagnostic: Original,
        files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::RestartUncertain {
                archives,
                diagnostic,
                files,
            },
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    pub(in super::super) fn preserve_refused_restart(
        &self,
        archives: [Original; 7],
        diagnostic: Original,
        files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::RefusedRestart {
                archives,
                diagnostic,
                files,
            },
            initial,
            recheck,
            confirm,
            |_| true,
        )
    }

    pub(in super::super) fn preserve_restart_timeout(
        &self,
        archives: [Original; 8],
        diagnostic: Original,
        files: [&[u8]; 2],
        initial: impl FnOnce() -> bool,
        recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
    ) -> Result<(), Failure> {
        self.preserve_mode(
            Preservation::RestartTimeout {
                archives,
                diagnostic,
                files,
            },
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
        preservation: Preservation<'_>,
        initial: impl FnOnce() -> bool,
        mut recheck: impl FnMut() -> bool,
        confirm: impl FnOnce() -> bool,
        mut fault: impl FnMut(Point) -> bool,
    ) -> Result<(), Failure> {
        let mut phase = Failure::Conflict;
        let result = (|| -> Result<(), ()> {
            let archive_name = preservation.archive();
            if let Preservation::Stopped { files, .. }
            | Preservation::Interrupted { files, .. }
            | Preservation::RefusedControl { files, .. }
            | Preservation::RefusedRestart { files, .. }
            | Preservation::RestartTimeout { files, .. }
            | Preservation::RestartUncertain { files, .. } = preservation
                && (files[0].is_empty()
                    || files[0].len() > crate::macos_config::MAX_CONFIGURATION_BYTES
                    || files[1].is_empty()
                    || files[1].len() > 64 * 1024)
            {
                return Err(());
            }
            if self.files[0].len() != 601_604
                || self.files[1..]
                    .iter()
                    .any(|file| file.is_empty() || file.len() > 16_384)
            {
                return Err(());
            }
            // Qualify every future Unix socket pathname before the first move.
            for name in preservation.sockets() {
                for path in [
                    self.directory.join(name),
                    self.directory.join(STAGING).join(name),
                    self.directory.join(archive_name).join(name),
                ] {
                    socket2::SockAddr::unix(path).map_err(|_| ())?;
                }
            }
            if !recheck() {
                return Err(());
            }
            let parent = socket::parent_identity(self.parent, self.directory)?;
            let originals = match preservation {
                Preservation::Failed => vec![],
                Preservation::Checked(original) => vec![(ARCHIVE, original)],
                Preservation::Unused(archives) => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                    (INTERRUPTED_ARCHIVE, archives[3]),
                    (REFUSED_CONTROL_ARCHIVE, archives[4]),
                ],
                Preservation::Stopped { archives, .. } => {
                    vec![(ARCHIVE, archives[0]), (CHECKED_ARCHIVE, archives[1])]
                }
                Preservation::RestartUncertain { archives, .. } => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                    (INTERRUPTED_ARCHIVE, archives[3]),
                    (REFUSED_CONTROL_ARCHIVE, archives[4]),
                    ("replacement-unused", archives[5]),
                ],
                Preservation::RefusedRestart { archives, .. } => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                    (INTERRUPTED_ARCHIVE, archives[3]),
                    (REFUSED_CONTROL_ARCHIVE, archives[4]),
                    ("replacement-unused", archives[5]),
                    ("replacement-restart-uncertain", archives[6]),
                ],
                Preservation::RestartTimeout { archives, .. } => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                    (INTERRUPTED_ARCHIVE, archives[3]),
                    (REFUSED_CONTROL_ARCHIVE, archives[4]),
                    ("replacement-unused", archives[5]),
                    ("replacement-restart-uncertain", archives[6]),
                    ("replacement-refused-restart", archives[7]),
                ],
                Preservation::RefusedControl { archives, .. } => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                    (INTERRUPTED_ARCHIVE, archives[3]),
                ],
                Preservation::Interrupted { archives, .. } => vec![
                    (ARCHIVE, archives[0]),
                    (CHECKED_ARCHIVE, archives[1]),
                    (STOPPED_ARCHIVE, archives[2]),
                ],
            };
            let archives = originals
                .into_iter()
                .map(|(name, original)| {
                    let file = open(self.parent, name, true)?;
                    let stamp = stamp(&file, true)?;
                    if stamp.original != original || original.dev != parent.0 {
                        return Err(());
                    }
                    Ok((name, Leaf { file, stamp }))
                })
                .collect::<Result<Vec<_>, ()>>()?;
            let directory = open(self.parent, EXECUTION, true)?;
            let directory_stamp = stamp(&directory, true)?;
            if directory_stamp.original != self.execution || self.execution.dev != parent.0 {
                return Err(());
            }
            let execution_leaves = if let Preservation::Stopped { files, .. }
            | Preservation::Interrupted { files, .. }
            | Preservation::RefusedControl { files, .. }
            | Preservation::RefusedRestart { files, .. }
            | Preservation::RestartTimeout { files, .. }
            | Preservation::RestartUncertain { files, .. } = preservation
            {
                STOPPED_FILES
                    .into_iter()
                    .zip(files)
                    .map(|(name, expected)| {
                        let file = open(&directory, name, false)?;
                        let stamp = stamp(&file, false)?;
                        if stamp.original.dev != parent.0 || stamp.length != expected.len() as u64 {
                            return Err(());
                        }
                        Ok(Leaf { file, stamp })
                    })
                    .collect::<Result<Vec<_>, ()>>()?
            } else {
                vec![]
            };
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
            let sockets = preservation
                .sockets()
                .iter()
                .enumerate()
                .map(|(index, name)| {
                    let found = socket::socket_stamp(self.parent, self.directory, name, self.acl)?;
                    let original = match preservation {
                        Preservation::Stopped { diagnostic, .. }
                        | Preservation::Interrupted { diagnostic, .. }
                        | Preservation::RefusedControl { diagnostic, .. }
                        | Preservation::RefusedRestart { diagnostic, .. }
                        | Preservation::RestartTimeout { diagnostic, .. }
                        | Preservation::RestartUncertain { diagnostic, .. }
                            if index == 1 =>
                        {
                            diagnostic
                        }
                        _ => self.socket,
                    };
                    if (Original {
                        dev: found.dev,
                        ino: found.ino,
                        changed: found.changed,
                    }) != original
                        || found.dev != parent.0
                    {
                        return Err(());
                    }
                    Ok(found)
                })
                .collect::<Result<Vec<_>, ()>>()?;
            let mut state = State {
                attempt: self,
                parent,
                directory,
                directory_stamp,
                leaves,
                prior,
                journal,
                archives,
                execution_leaves,
                preservation,
                sockets,
                location: Location::Original,
                moved: 0,
                sockets_moved: 0,
            };
            state.check(&mut recheck)?;
            if !initial() {
                return Err(());
            }
            state.check(&mut recheck)?;
            for name in preservation.sockets() {
                socket::inactive(&self.directory.join(name))?;
                state.check(&mut recheck)?;
            }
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
            for (index, name) in preservation.sockets().iter().copied().enumerate() {
                let step = 5 + index;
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
                state.sockets_moved += 1;
                let moved = socket::socket_stamp(
                    &state.directory,
                    &self.directory.join(STAGING),
                    name,
                    self.acl,
                )?;
                let old = state.sockets[index];
                if (moved.dev, moved.ino) != (old.dev, old.ino) || moved.changed < old.changed {
                    return Err(());
                }
                state.sockets[index] = moved;
                state.refresh_directory()?;
                if !fault(Point::Moved(step)) {
                    return Err(());
                }
                state.check(&mut recheck)?;
                state.sync(step, &mut recheck, &mut fault)?;
            }
            let step = 5 + preservation.sockets().len();
            state.check(&mut recheck)?;
            if !fault(Point::Move(step)) {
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
            if !fault(Point::Moved(step)) {
                return Err(());
            }
            state.check(&mut recheck)?;
            state.sync(step, &mut recheck, &mut fault)?;
            for name in preservation.sockets() {
                socket::inactive(&self.directory.join(archive_name).join(name))?;
                state.check(&mut recheck)?;
            }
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

#[cfg(test)]
#[path = "stopped_store_tests.rs"]
mod stopped_tests;
