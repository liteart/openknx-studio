// SPDX-License-Identifier: Apache-2.0
//! Single admission on the locked store. Only the unprivileged proof
//! can supply an arbitrary directory or a simulated operator identity.
use super::socket_access::restrict_socket;
use crate::{
    macos_config,
    macos_peer::ExpectedOperator,
    operator_browser::review_client::connection_probe::Proof,
    operator_connection::review_channel::{Cancellation, Handler, Operator},
    root_passkey::replacement::successor::{RouteLease, material::Prepared},
};
use exacl::{AclEntry, AclOption, Perm, getfacl};
use nix::unistd::geteuid;
use std::{
    fs::{self, File},
    os::unix::{
        fs::{FileTypeExt, MetadataExt, PermissionsExt},
        net::{UnixListener, UnixStream},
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

/// Unforgeable outside this module. The final clock sample follows the
/// second policy and socket check under the same lease.
pub(crate) struct Admission(Operator, RouteLease, Prepared, Cancellation, Duration);

impl Admission {
    pub(crate) fn into_parts(self) -> (Operator, RouteLease, Prepared, Cancellation, Duration) {
        (self.0, self.1, self.2, self.3, self.4)
    }
}

pub(crate) struct Endpoint {
    listener: Option<UnixListener>,
    directory: File,
    parent: PathBuf,
    path: PathBuf,
    directory_stamp: (u64, u64),
    socket_stamp: (u64, u64),
    deadline: Instant,
    expires: Duration,
    last_wall: Duration,
    lease: RouteLease,
    prepared: Prepared,
    policy: ExpectedOperator,
    cancellation: Cancellation,
    acl: String,
    #[cfg(test)]
    pub(crate) interrupt_receipt: bool,
    #[cfg(test)]
    pub(crate) before_frame: Option<std::sync::mpsc::SyncSender<()>>,
}

fn clock() -> Result<Duration, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Expired)
}

fn directory_stamp(file: &File) -> Result<(u64, u64), Error> {
    let meta = file.metadata().map_err(|_| Error::Directory)?;
    let mode = if cfg!(test) { 0o700 } else { 0o711 };
    if !meta.is_dir() || meta.uid() != geteuid().as_raw() || meta.mode() & 0o7777 != mode {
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

// Start both clocks before checking the installed image. A slow startup
// must not buy additional time for the first command.
struct Window {
    started: Instant,
    wall: Duration,
    deadline: Instant,
    expires: Option<Duration>,
}
impl Window {
    fn new(original: Instant) -> Result<Self, Error> {
        let started = Instant::now();
        let wall = clock()?;
        let deadline = original.min(Operator::session_deadline().map_err(Error::Admission)?);
        Ok(Self {
            started,
            wall,
            deadline,
            expires: None,
        })
    }

    fn device(original: Instant) -> Result<Self, Error> {
        let started = Instant::now();
        let wall = clock()?;
        let limit = Duration::from_secs(crate::root_passkey::DEVICE_REPLACEMENT_LIFETIME);
        let deadline = original.min(started.checked_add(limit).ok_or(Error::Expired)?);
        let expires = Some(
            wall.checked_add(
                deadline
                    .checked_duration_since(started)
                    .filter(|left| !left.is_zero())
                    .ok_or(Error::Expired)?,
            )
            .ok_or(Error::Expired)?,
        );
        Ok(Self {
            started,
            wall,
            deadline,
            expires,
        })
    }
}

// Called only from the dedicated connected host. The diagnostic checker
// cannot name a listener, handler, lease, policy or alternative directory.
#[cfg(not(test))]
#[allow(dead_code)] // Connected library entry until the service binary is linked.
pub(crate) fn admit_installed(
    cancellation: Cancellation,
    deadline: Instant,
) -> Result<Handler, Error> {
    installed(cancellation, deadline)?.admit()
}

#[cfg(not(test))]
pub(super) fn probe_installed(
    cancellation: Cancellation,
    deadline: Instant,
) -> Result<Proof, Error> {
    installed(cancellation, deadline)?.probe()
}

#[cfg(not(test))]
fn installed(cancellation: Cancellation, deadline: Instant) -> Result<Endpoint, Error> {
    let window = Window::new(deadline)?;
    install_window(cancellation, window)
}

#[cfg(not(test))]
fn installed_device(cancellation: Cancellation, deadline: Instant) -> Result<Endpoint, Error> {
    let window = Window::device(deadline)?;
    install_window(cancellation, window)
}

#[cfg(not(test))]
fn install_window(cancellation: Cancellation, window: Window) -> Result<Endpoint, Error> {
    if geteuid().as_raw() != 0 || nix::unistd::getegid().as_raw() != 0 {
        return Err(Error::Policy);
    }
    if cancellation.cancelled() {
        return Err(Error::Cancelled);
    }
    if Instant::now() >= window.deadline {
        return Err(Error::Expired);
    }
    let startup =
        super::replacement_host::qualify(cancellation.flag()).map_err(|_| Error::Policy)?;
    if !startup.material.is_device_replacement() {
        return Err(Error::Policy);
    }
    // This entry belongs to a dedicated one-use process. Keep the restrictive
    // mask for the entire process, including the interval before the ACL.
    nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_truncate(0o077));
    Endpoint::bind(
        Path::new(super::STORE),
        startup.lease,
        startup.material,
        startup.operator,
        startup.acl,
        cancellation,
        window,
    )
}

impl Endpoint {
    #[cfg(test)]
    pub(crate) fn fixture(
        parent: &Path,
        lease: RouteLease,
        prepared: Prepared,
        policy: ExpectedOperator,
        cancellation: Cancellation,
        original_deadline: Instant,
    ) -> Result<Self, Error> {
        Self::fixture_window(
            parent,
            lease,
            prepared,
            policy,
            cancellation,
            Window::new(original_deadline)?,
        )
    }

    #[cfg(test)]
    pub(crate) fn device_fixture(
        parent: &Path,
        lease: RouteLease,
        prepared: Prepared,
        policy: ExpectedOperator,
        cancellation: Cancellation,
        original_deadline: Instant,
    ) -> Result<Self, Error> {
        if !prepared.is_device_replacement() {
            return Err(Error::Policy);
        }
        Self::fixture_window(
            parent,
            lease,
            prepared,
            policy,
            cancellation,
            Window::device(original_deadline)?,
        )
    }

    #[cfg(test)]
    fn fixture_window(
        parent: &Path,
        lease: RouteLease,
        prepared: Prepared,
        policy: ExpectedOperator,
        cancellation: Cancellation,
        window: Window,
    ) -> Result<Self, Error> {
        if geteuid().as_raw() == 0 {
            return Err(Error::Directory);
        }
        let acl = crate::provisioning::native_operator_acl_uuid(policy.uid())
            .map_err(|_| Error::Policy)?;
        Self::bind(parent, lease, prepared, policy, acl, cancellation, window)
    }

    fn bind(
        parent: &Path,
        lease: RouteLease,
        prepared: Prepared,
        policy: ExpectedOperator,
        acl: String,
        cancellation: Cancellation,
        window: Window,
    ) -> Result<Self, Error> {
        let wall = clock()?;
        if wall < window.wall {
            return Err(Error::Expired);
        }
        let proposal_expires = Duration::from_secs(prepared.scope().expires_at_utc_seconds);
        let expires = window
            .expires
            .map_or(proposal_expires, |cap| proposal_expires.min(cap));
        let until = expires
            .checked_sub(window.wall)
            .filter(|left| !left.is_zero())
            .ok_or(Error::Expired)?;
        let deadline = window
            .deadline
            .min(window.started.checked_add(until).ok_or(Error::Expired)?);
        if cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        if Instant::now() >= deadline || wall >= expires {
            return Err(Error::Expired);
        }
        lease
            .check_handler(wall.as_secs(), (policy.uid(), policy.gid()), &prepared)
            .map_err(|_| Error::Policy)?;
        #[cfg(not(test))]
        let directory = macos_config::checked_directory(parent).map_err(|_| Error::Directory)?;
        #[cfg(test)]
        use nix::{
            fcntl::{OFlag, open},
            sys::stat::Mode,
        };
        #[cfg(test)]
        let directory = File::from(
            open(
                parent,
                OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_RDONLY | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Error::Directory)?,
        );
        lease
            .check_store(&directory)
            .map_err(|_| Error::Directory)?;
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
        if !matches!(fs::symlink_metadata(&path), Err(e) if e.kind()==std::io::ErrorKind::NotFound)
        {
            return Err(Error::Endpoint);
        }
        if cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let binding_wall = clock()?;
        if Instant::now() >= deadline || binding_wall < wall || binding_wall >= expires {
            return Err(Error::Expired);
        }
        let listener = UnixListener::bind(&path).map_err(|_| Error::Endpoint)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
            .map_err(|_| Error::Endpoint)?;
        let socket = socket_stamp(&path)?;
        restrict_socket(&path, policy.uid(), &acl).map_err(|_| Error::Endpoint)?;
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
            expires,
            last_wall: binding_wall,
            lease,
            prepared,
            policy,
            cancellation,
            acl,
            #[cfg(test)]
            interrupt_receipt: false,
            #[cfg(test)]
            before_frame: None,
        })
    }

    fn gate(&mut self) -> Result<(), Error> {
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let wall = clock()?;
        if wall < self.last_wall || Instant::now() >= self.deadline || wall >= self.expires {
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

    fn check_selected(&mut self) -> Result<(), Error> {
        self.gate()?;
        let acl = getfacl(
            &self.path,
            Some(AclOption::SYMLINK_ACL | AclOption::NATIVE_ID),
        )
        .map_err(|_| Error::Endpoint)?;
        if acl != [AclEntry::allow_user(&self.acl, Perm::WRITE, None)] {
            return Err(Error::Endpoint);
        }
        self.lease
            .check_store(&self.directory)
            .map_err(|_| Error::Directory)?;
        self.lease
            .check_handler(
                self.last_wall.as_secs(),
                (self.policy.uid(), self.policy.gid()),
                &self.prepared,
            )
            .map_err(|_| Error::Policy)?;
        self.gate()
    }

    fn accept_first(&mut self) -> Result<UnixStream, Error> {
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
        self.check_selected()?;
        #[cfg(test)]
        if let Some(signal) = self.before_frame.take() {
            signal.try_send(()).map_err(|_| Error::Policy)?;
        }
        Ok(stream)
    }

    pub(crate) fn probe(mut self) -> Result<Proof, Error> {
        if !self.prepared.is_device_replacement() {
            return Err(Error::Policy);
        }
        let stream = self.accept_first()?;
        let received = Operator::probe_until(
            stream,
            &self.policy,
            self.deadline,
            &self.cancellation,
            &self.prepared.selected_proposal_sha256(),
        );
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let (mut stream, proof) = received.map_err(Error::Admission)?;
        self.check_selected()?;
        crate::operator_connection::write_reply(&mut stream, &proof.reply(), self.deadline)
            .map_err(Error::Admission)?;
        self.check_selected()?;
        stream
            .shutdown(std::net::Shutdown::Write)
            .map_err(|_| Error::Endpoint)?;
        self.gate()?;
        Ok(proof)
    }

    pub(crate) fn admit(mut self) -> Result<Handler, Error> {
        let stream = self.accept_first()?;
        #[cfg(test)]
        let admitted =
            Operator::synthetic_until(stream, &self.policy, self.deadline, &self.cancellation);
        #[cfg(not(test))]
        let admitted =
            Operator::accept_until(stream, &self.policy, self.deadline, &self.cancellation);
        if self.cancellation.cancelled() {
            return Err(Error::Cancelled);
        }
        let operator = admitted.map_err(Error::Admission)?;
        self.check_selected()?;
        Ok(self.handler(operator))
    }

    fn handler(self, mut operator: Operator) -> Handler {
        operator.expires = operator.expires.min(self.expires.as_secs());
        #[cfg(test)]
        let operator = {
            let mut operator = operator;
            operator.interrupt_receipt = self.interrupt_receipt;
            operator
        };
        Handler::admitted(Admission(
            operator,
            self.lease,
            self.prepared,
            self.cancellation,
            self.last_wall,
        ))
    }
}

#[cfg(test)]
mod timing_tests {
    use super::*;

    #[test]
    fn device_review_endpoint_window_is_fixed_and_shorter_deadlines_remain_original() {
        let before = Instant::now();
        let original = before + Duration::from_secs(300);
        let diagnostic = Window::new(original).unwrap();
        assert!(diagnostic.deadline >= before + Duration::from_secs(120));
        assert!(diagnostic.deadline <= Instant::now() + Duration::from_secs(120));
        assert_eq!(diagnostic.expires, None);
        let device = Window::device(original).unwrap();
        assert_eq!(device.deadline, device.started + Duration::from_secs(200));
        assert_eq!(device.expires, Some(device.wall + Duration::from_secs(200)));

        let short = Instant::now() + Duration::from_millis(250);
        let diagnostic = Window::new(short).unwrap();
        assert_eq!(diagnostic.deadline, short);
        assert_eq!(diagnostic.expires, None);
        let device = Window::device(short).unwrap();
        assert_eq!(device.deadline, short);
        assert_eq!(device.expires, Some(device.wall + (short - device.started)));
        assert!(Window::device(Instant::now()).is_err());
    }
}
