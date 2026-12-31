// SPDX-License-Identifier: Apache-2.0
//! The ordinary comparison reads only operator files and named metadata.
//! A distinct installed command repeats it under the existing store lock.
#![forbid(unsafe_code)]
#[path = "checked_preservation.rs"]
pub(crate) mod preservation;
#[path = "unused_preservation.rs"]
pub(crate) mod unused;
use super::{Failure, Pair, checked_hex, clock, socket, source, source_error, store_path};
use nix::unistd::geteuid;
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File, Metadata},
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::Path,
};

const RECORDED: &str = "79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534";
const NAMES: [&str; 8] = [
    ".",
    "replacement-failed",
    "replacement-execution",
    "replacement-diagnostic.sock",
    "replacement.knxprod",
    "replacement-material.json",
    "replacement-selection.json",
    "replacement-host.json",
];
const ABSENT: [&str; 4] = [
    "replacement.sock",
    "operator.sock",
    "activation.pending",
    "replacement-execution.staging",
];
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Profile {
    Archived,
    Unused,
}
impl Profile {
    fn names(self) -> Vec<&'static str> {
        let mut names = NAMES.to_vec();
        if self == Self::Unused {
            names[3] = "replacement.sock";
            names.extend([
                "replacement-checked",
                "replacement-stopped",
                "replacement-interrupted",
                "replacement-refused-control",
            ]);
        }
        names
    }
}
const REFUSE: Failure = Failure::Source;
type Time = (i64, i64);

#[derive(Debug, Eq, PartialEq)]
pub struct Receipt {
    pub files_sha256: String,
    pub proposal_sha256: String,
    pub diagnostic_sha256: String,
    pub recorded_pair_sha256: String,
}

#[derive(Debug, Eq, PartialEq)]
struct Observation {
    dev: u64,
    ino: u64,
    mode: u32,
    uid: u32,
    gid: u32,
    links: u64,
    size: u64,
    modified: Time,
    changed: Time,
}

fn sane(time: Time, now: u64) -> bool {
    time.0 >= 0 && (0..1_000_000_000).contains(&time.1) && time.0 as u64 <= now
}

fn nanos(time: Time) -> i128 {
    i128::from(time.0) * 1_000_000_000 + i128::from(time.1)
}

impl Observation {
    fn read(m: Metadata, index: usize, account: (u32, u32), now: u64) -> Result<Self, Failure> {
        let kind = m.file_type();
        let mode = match index {
            0 if kind.is_dir() => 0o711,
            1 | 2 if kind.is_dir() => 0o700,
            3 if kind.is_socket() => 0o600,
            4..=7 if kind.is_file() => 0o600,
            _ => return Err(REFUSE),
        };
        let modified = (m.mtime(), m.mtime_nsec());
        let changed = (m.ctime(), m.ctime_nsec());
        if (m.uid(), m.gid()) != account
            || m.mode() & 0o7777 != mode
            || m.nlink() == 0
            || (index >= 3 && m.nlink() != 1)
            || !sane(modified, now)
            || !sane(changed, now)
            || modified > changed
        {
            return Err(REFUSE);
        }
        Ok(Self {
            dev: m.dev(),
            ino: m.ino(),
            mode: m.mode(),
            uid: m.uid(),
            gid: m.gid(),
            links: m.nlink(),
            size: m.len(),
            modified,
            changed,
        })
    }

    fn line(&self, name: &str) -> String {
        format!(
            "{name} {} {} {} {} {} {} {} {} {}\n",
            self.dev,
            self.ino,
            self.mode,
            self.uid,
            self.gid,
            self.links,
            self.size,
            nanos(self.modified),
            nanos(self.changed),
        )
    }
}

fn observations(
    directory: &Path,
    account: (u32, u32),
    now: u64,
    profile: Profile,
) -> Result<Vec<Observation>, Failure> {
    // Only these exact paths are inspected. ENOENT is required for each fence;
    // a dangling symlink is present, and permission errors are not absence.
    let mut observed = Vec::with_capacity(profile.names().len());
    for (index, name) in profile.names().into_iter().enumerate() {
        let path = if index == 0 {
            directory.to_path_buf()
        } else {
            directory.join(name)
        };
        observed.push(Observation::read(
            fs::symlink_metadata(path).map_err(|_| REFUSE)?,
            if index >= 8 { 1 } else { index },
            account,
            now,
        )?);
    }
    let mut absent = ABSENT.to_vec();
    if profile == Profile::Unused {
        absent[0] = "replacement-diagnostic.sock";
        absent.push("replacement-unused");
    }
    for name in absent {
        match fs::symlink_metadata(directory.join(name)) {
            Err(error) if error.raw_os_error() == Some(nix::libc::ENOENT) => {}
            _ => return Err(REFUSE),
        }
    }
    Ok(observed)
}

fn original_time(value: &OsStr) -> Result<Time, Failure> {
    let text = value.to_str().ok_or(Failure::Arguments)?;
    if text.len() != 19
        || !matches!(text.as_bytes()[0], b'1'..=b'9')
        || !text.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(Failure::Arguments);
    }
    let value: u64 = text.parse().map_err(|_| Failure::Arguments)?;
    Ok((
        (value / 1_000_000_000) as i64,
        (value % 1_000_000_000) as i64,
    ))
}

fn hash(bytes: impl AsRef<[u8]>) -> String {
    source::hex(&Sha256::digest(bytes.as_ref()))
}

fn receipt_text(pair: &Pair, archived: bool) -> String {
    format!(
        "archived={archived}\ndiagnostic_sha256={}\nproposal_sha256={}\n",
        pair.digest, pair.review.proposal
    )
}

// Only the administrator path takes its operator from the locked manifest.
// The comparison command still rejects root before inspecting any inputs.
struct Accounts {
    operator: u32,
    store: (u32, u32),
}

pub(super) struct Evidence {
    pair: Pair,
    invoker: u32,
    account: (u32, u32),
    observed: Vec<Observation>,
    profile: Profile,
    recorded: String,
}

impl Evidence {
    fn load(
        operator: &File,
        directory: &Path,
        accounts: Accounts,
        files: &str,
        original: Time,
        expected: &str,
        now: u64,
    ) -> Result<Self, Failure> {
        Self::load_profile(
            operator,
            directory,
            accounts,
            files,
            original,
            expected,
            now,
            Profile::Archived,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn load_profile(
        operator: &File,
        directory: &Path,
        accounts: Accounts,
        files: &str,
        original: Time,
        expected: &str,
        now: u64,
        profile: Profile,
    ) -> Result<Self, Failure> {
        let invoker = geteuid().as_raw();
        let Accounts {
            operator: reader,
            store: account,
        } = accounts;
        if reader == 0 || !sane(original, now) {
            return Err(REFUSE);
        }
        // Historical time reconstructs contents only; it never proves expiry.
        // Refuse incomplete local inputs before inspecting any protected name.
        let review = source::Set::load(operator, reader, original.0 as u64, Some(files))
            .map_err(source_error)?;
        if now < review.input.expires_at_utc_seconds {
            return Err(Failure::ReviewActive);
        }
        if review.snapshots().iter().any(|file| {
            !sane(file.stamp.mtime, now)
                || !sane(file.stamp.ctime, now)
                || file.stamp.mtime > file.stamp.ctime
                || file.stamp.mtime > original
                || if file.name == "replacement-preview.html" {
                    file.stamp.ctime >= (review.input.expires_at_utc_seconds as i64, 0)
                } else {
                    file.stamp.ctime > original
                }
        }) {
            return Err(REFUSE);
        }
        let observed = observations(directory, account, now, profile)?;
        let root = &observed[0];
        let archived = &observed[3];
        if original > archived.changed
            || original < archived.modified
            || (profile == Profile::Unused && original != archived.changed)
        {
            return Err(REFUSE);
        }
        // Pair::read binds the CURRENT archived inode to the ORIGINAL ctime.
        let pair = Pair::read(
            operator,
            reader,
            review,
            (root.dev, root.ino),
            socket::Stamp {
                dev: archived.dev,
                ino: archived.ino,
                changed: original,
            },
        )?;
        for name in ["connection-host.txt", "connection-operator.txt"] {
            let file = super::super::super::Snapshot::read_for(operator, name, 256, reader)
                .map_err(|_| REFUSE)?;
            if !sane(file.stamp.mtime, now)
                || !sane(file.stamp.ctime, now)
                || file.stamp.mtime > file.stamp.ctime
                || file.stamp.mtime < original
                || if profile == Profile::Unused {
                    file.stamp.ctime >= (pair.review.input.expires_at_utc_seconds as i64, 0)
                } else {
                    file.stamp.ctime > archived.changed
                }
            {
                return Err(REFUSE);
            }
        }
        pair.check(operator)?;
        let before = format!("closed-pair.v1 {} {}\n", nanos(original), pair.digest);
        let mut canonical = format!(
            "openknx-studio.expired-pair.v1\nfiles_sha256={}\ninspection_sha256={}\nbefore_sha256={}\npreservation_sha256={}\n",
            pair.review.pin,
            hash(receipt_text(&pair, false)),
            hash(&before),
            hash(receipt_text(&pair, true)),
        );
        if profile == Profile::Unused {
            canonical = format!(
                "openknx-studio.unused-pair.v1\nfiles_sha256={}\ninspection_sha256={}\nbefore_sha256={}\n",
                pair.review.pin,
                hash(receipt_text(&pair, false)),
                hash(&before),
            );
        }
        for (name, observation) in profile.names().into_iter().zip(&observed) {
            canonical.push_str(&observation.line(name));
        }
        let recorded = hash(canonical);
        if recorded != expected {
            return Err(REFUSE);
        }
        let evidence = Self {
            pair,
            invoker,
            account,
            observed,
            profile,
            recorded,
        };
        evidence.recheck(operator, directory, now)?;
        Ok(evidence)
    }

    pub(super) fn recheck(
        &self,
        operator: &File,
        directory: &Path,
        now: u64,
    ) -> Result<(), Failure> {
        if geteuid().as_raw() != self.invoker
            || now < self.pair.review.input.expires_at_utc_seconds
            || observations(directory, self.account, now, self.profile)? != self.observed
        {
            return Err(REFUSE);
        }
        self.pair.check(operator)?;
        if observations(directory, self.account, now, self.profile)? != self.observed {
            return Err(REFUSE);
        }
        Ok(())
    }

    fn receipt(&self) -> Receipt {
        Receipt {
            files_sha256: self.pair.review.pin.clone(),
            proposal_sha256: self.pair.review.proposal.clone(),
            diagnostic_sha256: self.pair.digest.clone(),
            recorded_pair_sha256: self.recorded.clone(),
        }
    }
}

fn inspect(
    operator: &File,
    directory: &Path,
    account: (u32, u32),
    files: &str,
    original: Time,
    expected: &str,
    mut time: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    let first = time()?;
    let accounts = Accounts {
        operator: geteuid().as_raw(),
        store: account,
    };
    let evidence = Evidence::load(
        operator, directory, accounts, files, original, expected, first,
    )?;
    let checked = time()?;
    if checked < first {
        return Err(Failure::Clock);
    }
    evidence.recheck(operator, directory, checked)?;
    let last = time()?;
    if last < checked {
        return Err(Failure::Clock);
    }
    evidence.recheck(operator, directory, last)?;
    Ok(evidence.receipt())
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    let [action, files, original] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if action != "--check-expired-pair" {
        return Err(Failure::Arguments);
    }
    let files = checked_hex(files, 64)?;
    let original = original_time(original)?;
    if geteuid().as_raw() == 0 {
        return Err(REFUSE);
    }
    let operator = super::super::super::current().map_err(|_| REFUSE)?;
    inspect(
        &operator,
        store_path()?,
        (0, 0),
        files,
        original,
        RECORDED,
        || clock().map_err(|_| Failure::Clock),
    )
}

#[cfg(test)]
pub(crate) fn fixture(
    operator: &File,
    directory: &Path,
    files: &str,
    original: &str,
    expected: &str,
    time: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    use nix::unistd::getegid;
    inspect(
        operator,
        directory,
        (geteuid().as_raw(), getegid().as_raw()),
        files,
        original_time(OsStr::new(original))?,
        expected,
        time,
    )
}
