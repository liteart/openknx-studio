// SPDX-License-Identifier: Apache-2.0
//! Connected test only. One private filesystem endpoint owns the selected
//! lease through admission. No installed listener or activation entry exists.
#![cfg(test)]
use super::socket_access::restrict_socket;
use crate::{
    macos_config,
    macos_peer::ExpectedOperator,
    operator_connection::review_channel::{Cancellation, Handler, Operator},
    root_passkey::replacement::successor::{RouteLease, material::Prepared},
};
use nix::{
    fcntl::{OFlag, open},
    sys::stat::Mode,
    unistd::geteuid,
};
use std::{
    fs::{self, File},
    os::unix::{
        fs::{FileTypeExt, MetadataExt, PermissionsExt},
        net::UnixListener,
    },
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Directory,
    Endpoint,
    Policy,
    Expired,
    Cancelled,
    Admission(crate::operator_connection::Error),
}

pub(crate) struct Endpoint {
    listener: Option<UnixListener>,
    directory: File,
    parent: PathBuf,
    path: PathBuf,
    directory_stamp: (u64, u64),
    socket_stamp: (u64, u64),
    deadline: Instant,
    last_wall: Duration,
    lease: RouteLease,
    prepared: Prepared,
    policy: ExpectedOperator,
    cancellation: Cancellation,
    pub(crate) interrupt_receipt: bool,
}

fn clock() -> Result<Duration, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Expired)
}

fn directory_stamp(file: &File) -> Result<(u64, u64), Error> {
    let meta = file.metadata().map_err(|_| Error::Directory)?;
    if !meta.is_dir() || meta.uid() != geteuid().as_raw() || meta.mode() & 0o7777 != 0o700 {
        return Err(Error::Directory);
    }
    macos_config::no_granting_acl(file).map_err(|_| Error::Directory)?;
    Ok((meta.dev(), meta.ino()))
}

fn socket_stamp(path: &Path) -> Result<(u64, u64), Error> {
    let meta = fs::symlink_metadata(path).map_err(|_| Error::Endpoint)?;
    if !meta.file_type().is_socket()
        || meta.uid() != geteuid().as_raw()
        || meta.mode() & 0o7777 != 0o600
        || meta.nlink() != 1
    {
        return Err(Error::Endpoint);
    }
    Ok((meta.dev(), meta.ino()))
}

impl Endpoint {
    pub(crate) fn fixture(
        parent: &Path,
        lease: RouteLease,
        prepared: Prepared,
        policy: ExpectedOperator,
        cancellation: Cancellation,
        original_deadline: Instant,
    ) -> Result<Self, Error> {
        if geteuid().as_raw() == 0 {
            return Err(Error::Directory);
        }
        let started = Instant::now();
        let wall = clock()?;
        let until = Duration::from_secs(prepared.scope().expires_at_utc_seconds)
            .checked_sub(wall)
            .filter(|left| !left.is_zero())
            .ok_or(Error::Expired)?;
        let deadline = original_deadline
            .min(Operator::fixture_deadline().map_err(Error::Admission)?)
            .min(started.checked_add(until).ok_or(Error::Expired)?);
        if cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(Error::Expired);
        }
        lease
            .check_handler(wall.as_secs(), (policy.uid(), policy.gid()), &prepared)
            .map_err(|_| Error::Policy)?;
        let directory = File::from(
            open(
                parent,
                OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_RDONLY | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Error::Directory)?,
        );
        let stamp = directory_stamp(&directory)?;
        let meta = fs::symlink_metadata(parent).map_err(|_| Error::Directory)?;
        if !meta.is_dir() || (meta.dev(), meta.ino()) != stamp {
            return Err(Error::Directory);
        }
        let leaf = Path::new(crate::operator_browser::review_client::REPLACEMENT_SOCKET)
            .file_name()
            .ok_or(Error::Endpoint)?;
        let path = parent.join(leaf);
        // No stale-file cleanup. bind is exclusive and any existing name blocks.
        if fs::symlink_metadata(&path).is_ok() {
            return Err(Error::Endpoint);
        }
        let listener = UnixListener::bind(&path).map_err(|_| Error::Endpoint)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
            .map_err(|_| Error::Endpoint)?;
        let socket = socket_stamp(&path)?;
        let uuid = crate::provisioning::native_operator_acl_uuid(policy.uid())
            .map_err(|_| Error::Policy)?;
        restrict_socket(&path, policy.uid(), &uuid).map_err(|_| Error::Endpoint)?;
        if socket_stamp(&path)? != socket {
            return Err(Error::Endpoint);
        }
        listener
            .set_nonblocking(true)
            .map_err(|_| Error::Endpoint)?;
        Ok(Self {
            listener: Some(listener),
            directory,
            parent: parent.into(),
            path,
            directory_stamp: stamp,
            socket_stamp: socket,
            deadline,
            last_wall: wall,
            lease,
            prepared,
            policy,
            cancellation,
            interrupt_receipt: false,
        })
    }

    fn gate(&mut self) -> Result<(), Error> {
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let wall = clock()?;
        if wall < self.last_wall
            || Instant::now() >= self.deadline
            || wall.as_secs() >= self.prepared.scope().expires_at_utc_seconds
        {
            return Err(Error::Expired);
        }
        self.last_wall = wall;
        let meta = fs::symlink_metadata(&self.parent).map_err(|_| Error::Directory)?;
        if !meta.is_dir()
            || (meta.dev(), meta.ino()) != self.directory_stamp
            || directory_stamp(&self.directory)? != self.directory_stamp
        {
            return Err(Error::Directory);
        }
        if socket_stamp(&self.path)? != self.socket_stamp {
            return Err(Error::Endpoint);
        }
        Ok(())
    }

    pub(crate) fn admit(mut self) -> Result<Handler, Error> {
        let stream = loop {
            self.gate()?;
            match self.listener.as_ref().ok_or(Error::Endpoint)?.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(2))
                }
                Err(_) => return Err(Error::Endpoint),
            }
        };
        // Close before reading the first frame. No queued second peer can be
        // admitted or obtain a fresh lifetime, even if the first peer is invalid.
        drop(self.listener.take());
        self.gate()?;
        self.lease
            .check_handler(
                self.last_wall.as_secs(),
                (self.policy.uid(), self.policy.gid()),
                &self.prepared,
            )
            .map_err(|_| Error::Policy)?;
        let admitted =
            Operator::synthetic_until(stream, &self.policy, self.deadline, &self.cancellation);
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let mut operator = admitted.map_err(Error::Admission)?;
        self.gate()?;
        operator.interrupt_receipt = self.interrupt_receipt;
        Ok(Handler::new(
            operator,
            self.lease,
            self.prepared,
            self.cancellation,
        ))
    }
}
