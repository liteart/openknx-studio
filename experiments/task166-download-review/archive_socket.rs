// SPDX-License-Identifier: Apache-2.0
//! Preserve one reconciled diagnostic socket. No unlink, repair or service action.
#![forbid(unsafe_code)]
use exacl::{AclEntry, AclOption, Perm, getfacl};
use nix::{
    fcntl::AtFlags,
    sys::stat::fstatat,
    unistd::{getegid, geteuid},
};
use socket2::{Domain, SockAddr, Socket, Type};
use std::{
    fs::{self, File, Metadata},
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::Path,
    time::Duration,
};

const SOURCE: &str = "replacement.sock";
const ARCHIVE: &str = "replacement-diagnostic.sock";
const FENCES: [&str; 2] = ["activation.pending", "replacement-execution.staging"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Failure {
    Refused,
    Uncertain,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Stamp {
    pub(super) dev: u64,
    pub(super) ino: u64,
    pub(super) changed: (i64, i64),
}

fn metadata(m: &Metadata, owner: u32, group: u32) -> Result<Stamp, ()> {
    if !m.file_type().is_socket()
        || m.mode() & 0o7777 != 0o600
        || m.nlink() != 1
        || m.uid() != owner
        || m.gid() != group
    {
        return Err(());
    }
    Ok(Stamp {
        dev: m.dev(),
        ino: m.ino(),
        changed: (m.ctime(), m.ctime_nsec()),
    })
}

pub(super) fn identify(directory: &Path, owner: u32, group: u32) -> Result<Stamp, Failure> {
    // This path needs only search permission on the protected directory.
    // Do not open it or attempt to read its ACL as the ordinary operator.
    let before = fs::symlink_metadata(directory).map_err(|_| Failure::Refused)?;
    if !before.is_dir() {
        return Err(Failure::Refused);
    }
    let path = directory.join(SOURCE);
    let socket = fs::symlink_metadata(&path).map_err(|_| Failure::Refused)?;
    let stamp = metadata(&socket, owner, group).map_err(|_| Failure::Refused)?;
    let after = fs::symlink_metadata(directory).map_err(|_| Failure::Refused)?;
    if !after.is_dir()
        || (before.dev(), before.ino()) != (after.dev(), after.ino())
        || metadata(
            &fs::symlink_metadata(path).map_err(|_| Failure::Refused)?,
            owner,
            group,
        )
        .map_err(|_| Failure::Refused)?
            != stamp
    {
        return Err(Failure::Refused);
    }
    Ok(stamp)
}

fn absent(parent: &File, name: &str) -> Result<(), ()> {
    match fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Err(nix::errno::Errno::ENOENT) => Ok(()),
        _ => Err(()),
    }
}

pub(super) fn parent_identity(parent: &File, directory: &Path) -> Result<(u64, u64), ()> {
    let held = parent.metadata().map_err(|_| ())?;
    let named = fs::symlink_metadata(directory).map_err(|_| ())?;
    if !held.is_dir()
        || !named.is_dir()
        || held.uid() != geteuid().as_raw()
        || held.mode() & 0o7777 != 0o711
        || held.nlink() == 0
        || (held.dev(), held.ino()) != (named.dev(), named.ino())
    {
        return Err(());
    }
    crate::macos_config::no_granting_acl(parent).map_err(|_| ())?;
    Ok((held.dev(), held.ino()))
}

pub(super) fn socket_stamp(
    parent: &File,
    directory: &Path,
    name: &str,
    acl: &str,
) -> Result<Stamp, ()> {
    let read = || -> Result<Stamp, ()> {
        let m = fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(|_| ())?;
        if m.st_uid != geteuid().as_raw()
            || m.st_gid != getegid().as_raw()
            || m.st_nlink != 1
            || m.st_mode & 0o7777 != 0o600
            || m.st_mode & nix::libc::S_IFMT != nix::libc::S_IFSOCK
        {
            return Err(());
        }
        let stamp = Stamp {
            dev: m.st_dev as u64,
            ino: m.st_ino,
            changed: (m.st_ctime, m.st_ctime_nsec),
        };
        if metadata(
            &fs::symlink_metadata(directory.join(name)).map_err(|_| ())?,
            geteuid().as_raw(),
            getegid().as_raw(),
        )? != stamp
        {
            return Err(());
        }
        Ok(stamp)
    };
    let before = read()?;
    if getfacl(
        &directory.join(name),
        Some(AclOption::NATIVE_ID | AclOption::SYMLINK_ACL),
    )
    .map_err(|_| ())?
        != [AclEntry::allow_user(acl, Perm::WRITE, None)]
        || read()? != before
    {
        return Err(());
    }
    Ok(before)
}

pub(super) fn inactive(path: &Path) -> Result<(), ()> {
    let socket = Socket::new(Domain::UNIX, Type::STREAM, None).map_err(|_| ())?;
    let address = SockAddr::unix(path).map_err(|_| ())?;
    // A successful connect, timeout, missing node or permissions error proves
    // nothing about retirement. Send no request bytes, even to a live peer.
    match socket.connect_timeout(&address, Duration::from_secs(1)) {
        Err(error) if error.raw_os_error() == Some(nix::libc::ECONNREFUSED) => Ok(()),
        _ => Err(()),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Point {
    Probed,
    Rename,
    Renamed,
    Sync,
}

pub(super) fn preserve(
    parent: &File,
    directory: &Path,
    acl: &str,
    expected: Stamp,
    recheck: impl FnMut() -> bool,
) -> Result<(), Failure> {
    preserve_with(parent, directory, acl, expected, recheck, |_| true)
}

fn preserve_with(
    parent: &File,
    directory: &Path,
    acl: &str,
    expected: Stamp,
    mut recheck: impl FnMut() -> bool,
    mut fault: impl FnMut(Point) -> bool,
) -> Result<(), Failure> {
    let identity = parent_identity(parent, directory).map_err(|_| Failure::Refused)?;
    let check = |name: &str,
                 missing: &str,
                 stamp: Stamp,
                 recheck: &mut dyn FnMut() -> bool|
     -> Result<(), ()> {
        if !recheck() || parent_identity(parent, directory)? != identity {
            return Err(());
        }
        for name in FENCES {
            absent(parent, name)?;
        }
        absent(parent, missing)?;
        if socket_stamp(parent, directory, name, acl)? != stamp
            || parent_identity(parent, directory)? != identity
        {
            return Err(());
        }
        Ok(())
    };
    let mut phase = Failure::Refused;
    let result = (|| -> Result<(), ()> {
        check(SOURCE, ARCHIVE, expected, &mut recheck)?;
        inactive(&directory.join(SOURCE))?;
        if !fault(Point::Probed) {
            return Err(());
        }
        check(SOURCE, ARCHIVE, expected, &mut recheck)?;
        if !fault(Point::Rename) {
            return Err(());
        }
        check(SOURCE, ARCHIVE, expected, &mut recheck)?;
        rustix::fs::renameat_with(
            parent,
            SOURCE,
            parent,
            ARCHIVE,
            rustix::fs::RenameFlags::NOREPLACE,
        )
        .map_err(|_| ())?;
        phase = Failure::Uncertain;
        if !fault(Point::Renamed) {
            return Err(());
        }
        let archived = socket_stamp(parent, directory, ARCHIVE, acl)?;
        // Rename may change ctime, but must retain the selected inode and ACL.
        if (archived.dev, archived.ino) != (expected.dev, expected.ino) {
            return Err(());
        }
        check(ARCHIVE, SOURCE, archived, &mut recheck)?;
        if !fault(Point::Sync) {
            return Err(());
        }
        parent.sync_all().map_err(|_| ())?;
        check(ARCHIVE, SOURCE, archived, &mut recheck)?;
        inactive(&directory.join(ARCHIVE))?;
        check(ARCHIVE, SOURCE, archived, &mut recheck)?;
        if !recheck() {
            return Err(());
        }
        Ok(())
    })();
    result.map_err(|_| phase)
}

#[cfg(test)]
#[path = "archive_socket_tests.rs"]
mod tests;
