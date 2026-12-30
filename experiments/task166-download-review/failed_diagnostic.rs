// SPDX-License-Identifier: Apache-2.0
//! Read-only comparison of one expired review and two recorded failures.
//! No protected state is inspected and no reusable review leaves this module.
use super::super::{Snapshot, Stamp, directory_for, stamp};
use super::{Failure, checked_hex, clock, source, source_error};
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::Mode,
    unistd::geteuid,
};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs::File, os::unix::fs::MetadataExt};

const CHILD: &str = "retained-failure";
const ORIGINALS: [(&str, usize); 10] = [
    ("publication.stderr", 0),
    ("publication.stdout", 512),
    ("publication.exit", 2),
    ("host-check.stderr", 0),
    ("host-check.stdout", 512),
    ("host-check.exit", 2),
    ("operator-exchange.stderr", 512),
    ("operator-exchange.exit", 2),
    ("host-exchange.stderr", 512),
    ("host-exchange.exit", 2),
];
const CONNECTIONS: [&str; 2] = ["connection-host.txt", "connection-operator.txt"];
const REFUSE: Failure = Failure::Source;
type Time = (i64, i64);

#[derive(Debug, Eq, PartialEq)]
pub struct Receipt {
    pub evidence_sha256: String,
    pub files_sha256: String,
    pub proposal_sha256: String,
}

#[derive(Eq, PartialEq)]
struct Directory {
    owner: u32,
    dev: u64,
    ino: u64,
    mtime: Time,
    ctime: Time,
}

impl Directory {
    fn read(file: &File, uid: u32) -> Result<Self, Failure> {
        let (dev, ino) = directory_for(file, uid).map_err(|_| REFUSE)?;
        let m = file.metadata().map_err(|_| REFUSE)?;
        if (m.dev(), m.ino()) != (dev, ino) {
            return Err(REFUSE);
        }
        Ok(Self {
            owner: uid,
            dev,
            ino,
            mtime: (m.mtime(), m.mtime_nsec()),
            ctime: (m.ctime(), m.ctime_nsec()),
        })
    }

    fn hash(&self, hash: &mut Sha256, name: &str) {
        hash.update(name.as_bytes());
        hash.update([0]);
        hash.update(self.owner.to_be_bytes());
        hash.update(self.dev.to_be_bytes());
        hash.update(self.ino.to_be_bytes());
        times(hash, self.mtime, self.ctime);
    }
}

fn child(parent: &File) -> Result<File, Failure> {
    openat(
        parent,
        CHILD,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|_| REFUSE)
}

// Snapshot intentionally rejects empty input. These two stderr files must
// instead be exactly empty, with the same descriptor/ACL/stamp discipline.
fn read(parent: &File, name: &'static str, maximum: usize, uid: u32) -> Result<Snapshot, Failure> {
    if maximum != 0 {
        return Snapshot::read_for(parent, name, maximum, uid).map_err(|_| REFUSE);
    }
    let file = File::from(
        openat(
            parent,
            name,
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| REFUSE)?,
    );
    let initial = stamp(&file, 0, uid).map_err(|_| REFUSE)?;
    if initial != stamp(&file, 0, uid).map_err(|_| REFUSE)? {
        return Err(REFUSE);
    }
    Ok(Snapshot {
        name,
        maximum: 0,
        stamp: initial,
        bytes: Vec::new(),
    })
}

fn recheck(parent: &File, snapshot: &Snapshot) -> Result<(), Failure> {
    let actual = read(
        parent,
        snapshot.name,
        snapshot.maximum,
        snapshot.stamp.owner,
    )?;
    if actual.stamp != snapshot.stamp || actual.bytes != snapshot.bytes {
        return Err(REFUSE);
    }
    Ok(())
}

fn valid_time(time: Time, now: u64) -> bool {
    time.0 >= 0 && (0..1_000_000_000).contains(&time.1) && time.0 as u64 <= now
}

fn file_time(file: &Snapshot, now: u64) -> bool {
    valid_time(file.stamp.mtime, now)
        && valid_time(file.stamp.ctime, now)
        && file.stamp.mtime <= file.stamp.ctime
}

fn times(hash: &mut Sha256, modified: Time, changed: Time) {
    for (seconds, nanos) in [modified, changed] {
        hash.update(seconds.to_be_bytes());
        hash.update(nanos.to_be_bytes());
    }
}

fn hash_file(hash: &mut Sha256, prefix: &str, file: &Snapshot) {
    hash.update(prefix.as_bytes());
    hash.update(file.name.as_bytes());
    hash.update([0]);
    let Stamp {
        owner,
        dev,
        ino,
        len,
        mtime,
        ctime,
    } = file.stamp;
    hash.update(owner.to_be_bytes());
    hash.update(dev.to_be_bytes());
    hash.update(ino.to_be_bytes());
    hash.update(len.to_be_bytes());
    times(hash, mtime, ctime);
    hash.update(&file.bytes);
}

struct Evidence {
    review: source::Set,
    owner: u32,
    reader: u32,
    parent: Directory,
    retained: Directory,
    copies: [Snapshot; 2],
    originals: [Snapshot; 10],
}

impl Evidence {
    // A separate offline administrator may compare this account's records
    // under the original store lock. No file can select its own owner.
    fn load(
        parent: &File,
        retained: &File,
        pin: &str,
        now: u64,
        uid: u32,
    ) -> Result<Self, Failure> {
        let reader = geteuid().as_raw();
        if uid == 0 || (reader != 0 && reader != uid) {
            return Err(REFUSE);
        }
        let original_parent = Directory::read(parent, uid)?;
        let retained_directory = Directory::read(retained, uid)?;
        let originals: [Snapshot; 10] = ORIGINALS
            .into_iter()
            .map(|(name, limit)| read(parent, name, limit, uid))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| REFUSE)?;
        let published = u64::try_from(originals[1].stamp.mtime.0).map_err(|_| REFUSE)?;
        let review =
            source::Set::load(retained, uid, published, Some(pin)).map_err(source_error)?;
        if now < review.input.expires_at_utc_seconds {
            return Err(Failure::ReviewActive);
        }
        let expected = format!(
            "published=true\nfiles_sha256={}\nproposal_sha256={}\npreview_sha256={}\n",
            review.pin, review.proposal, review.preview
        );
        let bytes: [&[u8]; 10] = [
            b"",
            expected.as_bytes(),
            b"0\n",
            b"",
            b"replacement_check.inputs_verified: Protected host inputs checked. No connection was started.\n",
            b"0\n",
            b"replacement_session.arguments: Select exactly one supported mode.\n",
            b"1\n",
            b"replacement_session.diagnostic: The protected check did not complete. Reconcile any retained endpoint.\n",
            b"1\n",
        ];
        if originals
            .iter()
            .zip(bytes)
            .any(|(file, bytes)| file.bytes != bytes)
        {
            return Err(REFUSE);
        }
        let copies: [Snapshot; 2] = CONNECTIONS
            .into_iter()
            .map(|name| read(retained, name, 7, uid))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| REFUSE)?;
        if copies.iter().any(|file| file.bytes != b"exit=1\n") {
            return Err(REFUSE);
        }
        let evidence = Self {
            review,
            owner: uid,
            reader,
            parent: original_parent,
            retained: retained_directory,
            copies,
            originals,
        };
        evidence.chronology(now)?;
        evidence.recheck(parent, retained)?;
        Ok(evidence)
    }

    fn chronology(&self, now: u64) -> Result<(), Failure> {
        let expires =
            i64::try_from(self.review.input.expires_at_utc_seconds).map_err(|_| REFUSE)?;
        if self.originals.iter().any(|file| !file_time(file, now))
            || self
                .originals
                .windows(2)
                .any(|files| files[0].stamp.ctime > files[1].stamp.mtime)
            || self.originals[9].stamp.ctime >= (expires, 0)
        {
            return Err(REFUSE);
        }
        let start = self.originals[6].stamp.mtime;
        let end = self.originals[9].stamp.ctime;
        let nanos =
            |(seconds, fraction): Time| i128::from(seconds) * 1_000_000_000 + i128::from(fraction);
        if !(0..=30_000_000_000).contains(&(nanos(end) - nanos(start))) {
            return Err(REFUSE);
        }
        if self
            .review
            .snapshots()
            .iter()
            .chain(&self.copies)
            .any(|file| !file_time(file, now) || file.stamp.mtime < end)
            || [&self.parent, &self.retained].iter().any(|directory| {
                !valid_time(directory.mtime, now)
                    || !valid_time(directory.ctime, now)
                    || directory.mtime > directory.ctime
            })
        {
            return Err(REFUSE);
        }
        Ok(())
    }

    fn check_directories(&self, parent: &File, retained: &File) -> Result<(), Failure> {
        if geteuid().as_raw() != self.reader
            || Directory::read(parent, self.owner)? != self.parent
            || Directory::read(retained, self.owner)? != self.retained
            || Directory::read(&child(parent)?, self.owner)? != self.retained
        {
            return Err(REFUSE);
        }
        Ok(())
    }

    fn recheck(&self, parent: &File, retained: &File) -> Result<(), Failure> {
        self.check_directories(parent, retained)?;
        self.review.recheck(retained).map_err(|_| REFUSE)?;
        for file in &self.copies {
            recheck(retained, file)?;
        }
        for file in &self.originals {
            recheck(parent, file)?;
        }
        self.check_directories(parent, retained)
    }

    fn receipt(&self) -> Receipt {
        let mut digest = Sha256::new();
        digest.update(b"openknx-studio.failed-diagnostic.v1\0");
        digest.update(self.owner.to_be_bytes());
        self.parent.hash(&mut digest, ".");
        self.retained.hash(&mut digest, CHILD);
        digest.update(self.review.pin.as_bytes());
        for file in self.review.snapshots().iter().chain(&self.copies) {
            hash_file(&mut digest, "retained-failure/", file);
        }
        for file in &self.originals {
            hash_file(&mut digest, "", file);
        }
        Receipt {
            evidence_sha256: source::hex(&digest.finalize()),
            files_sha256: self.review.pin.clone(),
            proposal_sha256: self.review.proposal.clone(),
        }
    }
}

fn inspect(
    parent: &File,
    pin: &str,
    mut clock: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    let first = clock()?;
    let retained = child(parent)?;
    let evidence = Evidence::load(parent, &retained, pin, first, geteuid().as_raw())?;
    let receipt = evidence.receipt();
    let checked = clock()?;
    if checked < first || checked < evidence.review.input.expires_at_utc_seconds {
        return Err(Failure::Clock);
    }
    evidence.recheck(parent, &retained)?;
    let last = clock()?;
    if last < checked || last < evidence.review.input.expires_at_utc_seconds {
        return Err(Failure::Clock);
    }
    Ok(receipt)
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    let [action, pin] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if action != "--check-expired-diagnostic" {
        return Err(Failure::Arguments);
    }
    let pin = checked_hex(pin, 64)?;
    let parent = super::super::current().map_err(|_| REFUSE)?;
    inspect(&parent, pin, || clock().map_err(|_| Failure::Clock))
}

#[cfg(test)]
pub(crate) fn fixture(
    parent: &File,
    pin: &str,
    clock: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    inspect(parent, pin, clock)
}
