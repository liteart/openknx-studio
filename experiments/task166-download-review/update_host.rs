// SPDX-License-Identifier: Apache-2.0
//! One explicitly selected exchange of two fixed, reviewed host images.
//! Requires exclusive administrative coordination: process observations do not
//! isolate this operation from another privileged writer or service launch.
#![forbid(unsafe_code)]

use crate::{macos_config, macos_service, service_upgrade};
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::Mode,
    unistd::{getegid, geteuid},
};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::File,
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    path::Path,
};

const HELPERS: &str = "/Library/PrivilegedHelperTools";
const STORE: &str = "/private/var/db/org.openknxstudio.operator";
const UPDATER: &str = "org.openknxstudio.replacement-update236";
const CURRENT: &str = "org.openknxstudio.replacement";
const NEXT: &str = "org.openknxstudio.replacement-next233";
const EXECUTABLE: &str = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update236";
const SERVICE_IMAGES: [&str; 3] = [
    "/Library/PrivilegedHelperTools/org.openknxstudio.operator",
    "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
    "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next233",
];
const MAX_IMAGE: u64 = 128 * 1024 * 1024;
// Task-220 control220 and Task-233 restart diagnostic foreground inventories, respectively.
const OLD_SHA: &str = "3976555d5a75541c696ce84fabaefbb6413fceddda1064a927245b67d904cd0a";
const OLD_CODE: &str = "d21698bc6e97c9cee1df574b0c764ea0b01295bd";
const NEW_SHA: &str = "33028ed5ca06673bf69d207dede33b0e1702cc75fa799bf230b4db9ecd8b58cc";
const NEW_CODE: &str = "8923ff99d48ba1c1d454856762b98e4804bf5477";
const FILES: [&str; 5] = [
    "config.json",
    "service-manifest.json",
    "write-plan.json",
    "verified-assertion.json",
    "enrollment.lock",
];
const DIRECTORIES: [&str; 8] = [
    "execution",
    "replacement-failed",
    "replacement-checked",
    "replacement-stopped",
    "replacement-interrupted",
    "replacement-refused-control",
    "replacement-unused",
    "replacement-restart-uncertain",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Arguments,
    Installation,
    State,
    Busy,
    Conflict,
    Uncertain,
}

impl Error {
    pub fn message(self) -> &'static str {
        match self {
            Self::Arguments => {
                "replacement_update.arguments: Select one fixed action and the reviewed updater SHA-256 and CDHash."
            }
            Self::Installation => {
                "replacement_update.installation: The installed updater or protected directories did not match."
            }
            Self::State => {
                "replacement_update.state: The reviewed image pair or retired store did not match. Preserve all entries."
            }
            Self::Busy => {
                "replacement_update.busy: The existing enrollment lock is unavailable. No exchange was attempted."
            }
            Self::Conflict => {
                "replacement_update.conflict: Service absence could not be established. No exchange was attempted."
            }
            Self::Uncertain => {
                "replacement_update.uncertain: The exchange outcome is uncertain. Preserve both fixed names and reconcile before any further action. No automatic retry or reversal is permitted."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Activate,
    Restore,
}

impl Action {
    fn message(self) -> &'static str {
        match self {
            Self::Activate => {
                "replacement_update.activated: Reviewed host exchanged and synced; prior host retained at the next name. No service or device operation was started."
            }
            Self::Restore => {
                "replacement_update.restored: Original host exchanged back and synced; reviewed host retained at the next name. No service or device operation was started."
            }
        }
    }
}

fn hex<const N: usize>(text: &str) -> Result<[u8; N], Error> {
    if text.len() != N * 2
        || !text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(Error::Arguments);
    }
    let mut bytes = [0; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16)
            .map_err(|_| Error::Arguments)?;
    }
    if bytes == [0; N] {
        return Err(Error::Arguments);
    }
    Ok(bytes)
}

fn arguments(args: &[OsString]) -> Result<(Action, [u8; 32], &str), Error> {
    let [action, image, code] = args else {
        return Err(Error::Arguments);
    };
    let action = if action == "--activate-reviewed-host" {
        Action::Activate
    } else if action == "--restore-reviewed-host" {
        Action::Restore
    } else {
        return Err(Error::Arguments);
    };
    let image = hex(image.to_str().ok_or(Error::Arguments)?)?;
    let code = code.to_str().ok_or(Error::Arguments)?;
    hex::<20>(code)?;
    Ok((action, image, code))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    dev: u64,
    ino: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

fn stamp(file: &File, owner: u32, group: u32, mode: u32, directory: bool) -> Result<Stamp, Error> {
    let m = file.metadata().map_err(|_| Error::State)?;
    if m.uid() != owner
        || m.gid() != group
        || m.mode() & 0o7777 != mode
        || if directory {
            !m.is_dir() || m.nlink() == 0
        } else {
            !m.is_file() || m.nlink() != 1
        }
    {
        return Err(Error::State);
    }
    macos_config::no_granting_acl(file).map_err(|_| Error::State)?;
    Ok(Stamp {
        dev: m.dev(),
        ino: m.ino(),
        size: m.len(),
        modified: (m.mtime(), m.mtime_nsec()),
        changed: (m.ctime(), m.ctime_nsec()),
    })
}

fn open(parent: &File, name: &str, directory: bool) -> Result<File, Error> {
    let mut flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
    if directory {
        flags |= OFlag::O_DIRECTORY;
    }
    openat(parent, name, flags, Mode::empty())
        .map(File::from)
        .map_err(|_| Error::State)
}

fn entries(parent: &File) -> Result<Vec<Vec<u8>>, Error> {
    let mut found = Vec::new();
    for entry in rustix::fs::Dir::read_from(parent).map_err(|_| Error::State)? {
        let entry = entry.map_err(|_| Error::State)?;
        let name = entry.file_name().to_bytes();
        if matches!(name, b"." | b"..") {
            continue;
        }
        if found.len() == FILES.len() + DIRECTORIES.len() {
            return Err(Error::State);
        }
        found.push(name.to_vec());
    }
    found.sort();
    Ok(found)
}

struct Context<'a> {
    helpers: &'a File,
    store: &'a File,
    owner: u32,
    group: u32,
}

fn retired(cx: &Context<'_>) -> Result<Vec<Stamp>, Error> {
    let mut expected: Vec<_> = FILES
        .iter()
        .chain(&DIRECTORIES)
        .map(|s| s.as_bytes().to_vec())
        .collect();
    expected.sort();
    if entries(cx.store)? != expected {
        return Err(Error::State);
    }
    let mut stamps = vec![stamp(cx.store, cx.owner, cx.group, 0o711, true)?];
    for name in FILES {
        let file = open(cx.store, name, false)?;
        let observed = stamp(&file, cx.owner, cx.group, 0o600, false)?;
        if name == "enrollment.lock" && observed.size != 0 {
            return Err(Error::State);
        }
        stamps.push(observed);
    }
    // These directories are retired evidence, not authority. Their contents
    // remain unopened; any metadata change during the exchange stops success.
    for name in DIRECTORIES {
        stamps.push(stamp(
            &open(cx.store, name, true)?,
            cx.owner,
            cx.group,
            0o700,
            true,
        )?);
    }
    Ok(stamps)
}

fn existing_lock(cx: &Context<'_>) -> Result<File, Error> {
    let lock = File::from(
        openat(
            cx.store,
            "enrollment.lock",
            OFlag::O_RDWR | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK,
            Mode::empty(),
        )
        .map_err(|_| Error::State)?,
    );
    if stamp(&lock, cx.owner, cx.group, 0o600, false)?.size != 0 {
        return Err(Error::State);
    }
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .map_err(|_| Error::Busy)?;
    Ok(lock)
}

#[derive(Clone, Copy)]
struct Pins<'a> {
    sha: [u8; 32],
    code: &'a str,
}

fn image(cx: &Context<'_>, name: &str, pins: Pins<'_>) -> Result<Stamp, Error> {
    let file = open(cx.helpers, name, false)?;
    let before = stamp(&file, cx.owner, cx.group, 0o755, false)?;
    if before.size == 0 || before.size > MAX_IMAGE {
        return Err(Error::State);
    }
    let mut hash = Sha256::new();
    let mut reader = (&file).take(MAX_IMAGE + 1);
    let mut total = 0;
    let mut buffer = [0; 32768];
    loop {
        let n = reader.read(&mut buffer).map_err(|_| Error::State)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > MAX_IMAGE {
            return Err(Error::State);
        }
        hash.update(&buffer[..n]);
    }
    if total != before.size
        || <[u8; 32]>::from(hash.finalize()) != pins.sha
        || stamp(&file, cx.owner, cx.group, 0o755, false)? != before
    {
        return Err(Error::State);
    }
    Ok(before)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Prepared,
    Exchanged,
    Synced,
}

fn exchange(
    cx: &Context<'_>,
    action: Action,
    old: Pins<'_>,
    new: Pins<'_>,
    mut signature: impl FnMut(&str, Pins<'_>) -> Result<(), Error>,
    mut quiet: impl FnMut() -> Result<(), Error>,
    mut fault: impl FnMut(Stage) -> Result<(), Error>,
) -> Result<(), Error> {
    let initial = retired(cx)?;
    let lock = existing_lock(cx)?;
    let lock_stamp = stamp(&lock, cx.owner, cx.group, 0o600, false)?;
    let (current, next) = if action == Action::Activate {
        (old, new)
    } else {
        (new, old)
    };
    let first = image(cx, CURRENT, current)?;
    let second = image(cx, NEXT, next)?;
    if (first.dev, first.ino) == (second.dev, second.ino) {
        return Err(Error::State);
    }
    signature(CURRENT, current)?;
    signature(NEXT, next)?;
    quiet()?;
    fault(Stage::Prepared)?;
    if retired(cx)? != initial
        || stamp(&lock, cx.owner, cx.group, 0o600, false)? != lock_stamp
        || image(cx, CURRENT, current)? != first
        || image(cx, NEXT, next)? != second
    {
        return Err(Error::State);
    }
    // From this call onward every error is uncertain. Never retry or exchange
    // back automatically, even if a later inspection appears conclusive.
    let finish = (|| {
        rustix::fs::renameat_with(
            cx.helpers,
            CURRENT,
            cx.helpers,
            NEXT,
            rustix::fs::RenameFlags::EXCHANGE,
        )
        .map_err(|_| Error::Uncertain)?;
        fault(Stage::Exchanged)?;
        cx.helpers.sync_all().map_err(|_| Error::Uncertain)?;
        fault(Stage::Synced)?;
        let after_first = image(cx, CURRENT, next)?;
        let after_second = image(cx, NEXT, current)?;
        if (after_first.dev, after_first.ino) != (second.dev, second.ino)
            || (after_second.dev, after_second.ino) != (first.dev, first.ino)
            || retired(cx)? != initial
            || stamp(&lock, cx.owner, cx.group, 0o600, false)? != lock_stamp
        {
            return Err(Error::State);
        }
        signature(CURRENT, next)?;
        signature(NEXT, current)?;
        quiet()?;
        if retired(cx)? != initial
            || image(cx, CURRENT, next)? != after_first
            || image(cx, NEXT, current)? != after_second
        {
            return Err(Error::State);
        }
        Ok(())
    })();
    finish.map_err(|_| Error::Uncertain)
}

fn installed(sha: [u8; 32], code: &str) -> Result<(File, File), Error> {
    if geteuid().as_raw() != 0
        || getegid().as_raw() != 0
        || std::env::current_exe().map_err(|_| Error::Installation)? != Path::new(EXECUTABLE)
    {
        return Err(Error::Installation);
    }
    for (path, mode) in [
        ("/Library", 0o755),
        (HELPERS, 0o1755),
        ("/private", 0o755),
        ("/private/var", 0o755),
        ("/private/var/db", 0o755),
        (STORE, 0o711),
    ] {
        let directory =
            macos_config::checked_directory(Path::new(path)).map_err(|_| Error::Installation)?;
        stamp(&directory, 0, 0, mode, true).map_err(|_| Error::Installation)?;
    }
    let helpers =
        macos_config::checked_directory(Path::new(HELPERS)).map_err(|_| Error::Installation)?;
    let store =
        macos_config::checked_directory(Path::new(STORE)).map_err(|_| Error::Installation)?;
    stamp(&open(&helpers, UPDATER, false)?, 0, 0, 0o755, false).map_err(|_| Error::Installation)?;
    service_upgrade::verify_installed_image(Path::new(EXECUTABLE), sha, code)
        .map_err(|_| Error::Installation)?;
    macos_service::verify_running_image(code).map_err(|_| Error::Installation)?;
    Ok((helpers, store))
}

pub fn run(args: Vec<OsString>) -> Result<(), Error> {
    let (action, sha, code) = arguments(&args)?;
    let (helpers, store) = installed(sha, code)?;
    let cx = Context {
        helpers: &helpers,
        store: &store,
        owner: 0,
        group: 0,
    };
    let identity = |f: &File| {
        f.metadata()
            .map(|m| (m.dev(), m.ino()))
            .map_err(|_| Error::Installation)
    };
    let original = (identity(&helpers)?, identity(&store)?);
    exchange(
        &cx,
        action,
        Pins {
            sha: hex(OLD_SHA)?,
            code: OLD_CODE,
        },
        Pins {
            sha: hex(NEW_SHA)?,
            code: NEW_CODE,
        },
        |name, pins| {
            service_upgrade::verify_installed_image(
                &Path::new(HELPERS).join(name),
                pins.sha,
                pins.code,
            )
            .map_err(|_| Error::State)
        },
        || {
            let (helpers, store) = installed(sha, code)?;
            if (identity(&helpers)?, identity(&store)?) != original {
                return Err(Error::Installation);
            }
            for path in SERVICE_IMAGES {
                service_upgrade::no_open_service_image(path).map_err(|_| Error::Conflict)?;
            }
            Ok(())
        },
        |_| Ok(()),
    )?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{}", action.message())
        .and_then(|()| out.flush())
        .map_err(|_| Error::Uncertain)
}

#[cfg(test)]
#[path = "update_host_tests.rs"]
mod tests;
