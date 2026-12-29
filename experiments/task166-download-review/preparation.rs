// SPDX-License-Identifier: Apache-2.0
//! Offline non-authorizing file preparation in one private current directory.
#[path = "preview.rs"]
mod preview;
use super::{Selection, material, unique_json};
use crate::{macos_config, macos_service::replacement_host};
use knust::protocol::IndividualAddress;
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256,
    glass_lite_plan::{Readback, ReadbackLoadState, ReadbackSpan, Target},
    sha256,
};
use nix::{
    fcntl::{OFlag, open, openat},
    sys::stat::Mode,
    unistd::geteuid,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::File,
    io::{Read, Write},
    net::SocketAddrV4,
    os::unix::fs::MetadataExt,
    time::{SystemTime, UNIX_EPOCH},
};

const SELECTION: &str = "replacement-selection.json";
const HOST: &str = "replacement-host.json";
const LIMIT: usize = 16_384;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Arguments,
    OperatorRequired,
    Inputs,
    Changed,
    Expired,
    ExistingOutput,
    Output,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema: u8,
    property_plan_sha256: [u8; 32],
    property_file_sha256: [u8; 32],
    spent_assertion_sha256: [u8; 32],
    property_manifest_sha256: [u8; 32],
    executable_sha256: [u8; 32],
    executable_cdhash: String,
    material_sha256: [u8; 32],
    gateway: SocketAddrV4,
    expires_at_utc_seconds: u64,
    baseline: Baseline,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    individual: [u8; 3],
    serial: [u8; 6],
    mask: u16,
    application: [u8; 5],
    secure_required: bool,
    load_states: [LoadState; 3],
    spans: [Span; 5],
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LoadState {
    Loaded,
    Unloaded,
    Loading,
    Unknown,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Span {
    address: u16,
    data: Vec<u8>,
}

impl Baseline {
    fn readback<T>(
        &self,
        inspect: impl FnOnce(Readback<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let [area, line, device] = self.individual;
        let address = IndividualAddress::try_new(area, line, device).map_err(|_| Error::Inputs)?;
        if self.secure_required
            || self
                .load_states
                .iter()
                .any(|state| !matches!(state, LoadState::Loaded))
        {
            return Err(Error::Inputs);
        }
        for (span, (address, length)) in self.spans.iter().zip([
            (0x4000, 1),
            (0x4003, 2),
            (0x4201, 3),
            (0x4400, 364),
            (0x456c, 498),
        ]) {
            if span.address != address || span.data.len() != length {
                return Err(Error::Inputs);
            }
        }
        let spans = self.spans.each_ref().map(|span| ReadbackSpan {
            address: span.address,
            data: &span.data,
        });
        inspect(Readback {
            target: Target {
                address: address.raw(),
                serial: self.serial,
                mask: self.mask,
                application: self.application,
                secure_required: self.secure_required,
            },
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        })
    }
}

// Descriptor metadata is compared across each bounded read and every recheck.
#[derive(PartialEq, Eq)]
struct Stamp {
    owner: u32,
    dev: u64,
    ino: u64,
    len: u64,
    mtime: (i64, i64),
    ctime: (i64, i64),
}
struct Snapshot {
    name: &'static str,
    maximum: usize,
    stamp: Stamp,
    bytes: Vec<u8>,
}

fn stamp(file: &File, maximum: usize, owner: u32) -> Result<Stamp, Error> {
    let metadata = file.metadata().map_err(|_| Error::Inputs)?;
    if !metadata.is_file()
        || metadata.mode() & 0o7777 != 0o600
        || metadata.nlink() != 1
        || metadata.uid() != owner
        || metadata.len() > maximum as u64
    {
        return Err(Error::Inputs);
    }
    macos_config::no_granting_acl(file).map_err(|_| Error::Inputs)?;
    Ok(Stamp {
        owner,
        dev: metadata.dev(),
        ino: metadata.ino(),
        len: metadata.len(),
        mtime: (metadata.mtime(), metadata.mtime_nsec()),
        ctime: (metadata.ctime(), metadata.ctime_nsec()),
    })
}

impl Snapshot {
    fn read(parent: &File, name: &'static str, maximum: usize) -> Result<Self, Error> {
        Self::read_for(parent, name, maximum, geteuid().as_raw())
    }

    fn read_for(
        parent: &File,
        name: &'static str,
        maximum: usize,
        owner: u32,
    ) -> Result<Self, Error> {
        let file = File::from(
            openat(
                parent,
                name,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Error::Inputs)?,
        );
        let initial = stamp(&file, maximum, owner)?;
        let mut bytes = Vec::new();
        (&file)
            .take(maximum as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Inputs)?;
        if bytes.is_empty()
            || bytes.len() > maximum
            || initial.len != bytes.len() as u64
            || initial != stamp(&file, maximum, owner)?
        {
            return Err(Error::Changed);
        }
        Ok(Self {
            name,
            maximum,
            stamp: initial,
            bytes,
        })
    }
    fn recheck(&self, parent: &File) -> Result<(), Error> {
        let current = Self::read_for(parent, self.name, self.maximum, self.stamp.owner)?;
        if self.stamp != current.stamp || self.bytes != current.bytes {
            return Err(Error::Changed);
        }
        Ok(())
    }
}

fn directory(parent: &File) -> Result<(u64, u64), Error> {
    directory_for(parent, geteuid().as_raw())
}

fn directory_for(parent: &File, owner: u32) -> Result<(u64, u64), Error> {
    let metadata = parent.metadata().map_err(|_| Error::Inputs)?;
    if !metadata.is_dir() || metadata.uid() != owner || metadata.mode() & 0o7777 != 0o700 {
        return Err(Error::Inputs);
    }
    macos_config::no_granting_acl(parent).map_err(|_| Error::Inputs)?;
    Ok((metadata.dev(), metadata.ino()))
}

fn absent(parent: &File, name: &str) -> Result<(), Error> {
    match rustix::fs::statat(parent, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW) {
        Err(rustix::io::Errno::NOENT) => Ok(()),
        _ => Err(Error::ExistingOutput),
    }
}

fn write_new(parent: &File, name: &str, bytes: &[u8]) -> Result<(), Error> {
    let maximum = if name == preview::NAME {
        preview::MAX_BYTES
    } else {
        LIMIT
    };
    if bytes.is_empty() || bytes.len() > maximum {
        return Err(Error::Output);
    }
    let mut file = File::from(
        openat(
            parent,
            name,
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::S_IRUSR | Mode::S_IWUSR,
        )
        .map_err(|_| Error::Output)?,
    );
    nix::sys::stat::fchmod(&file, Mode::S_IRUSR | Mode::S_IWUSR).map_err(|_| Error::Output)?;
    stamp(&file, maximum, geteuid().as_raw()).map_err(|_| Error::Output)?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .and_then(|_| parent.sync_all())
        .map_err(|_| Error::Output)
}

enum Action {
    Prepare,
    Preview,
}

fn decode(preparation: &Snapshot, material: &Snapshot, archive: &Snapshot) -> Result<Input, Error> {
    if sha256(&archive.bytes) != GLASS_LITE_REGISTERED_SHA256 {
        return Err(Error::Inputs);
    }
    if preparation
        .bytes
        .iter()
        .find(|byte| !byte.is_ascii_whitespace())
        != Some(&b'{')
    {
        return Err(Error::Inputs);
    }
    let value: serde_json::Value = unique_json(&preparation.bytes).map_err(|_| Error::Inputs)?;
    if !value["baseline"].is_object()
        || value["baseline"]["spans"]
            .as_array()
            .is_none_or(|spans| spans.iter().any(|span| !span.is_object()))
        || value["baseline"]["load_states"]
            .as_array()
            .is_none_or(|states| states.iter().any(|state| !state.is_string()))
    {
        return Err(Error::Inputs);
    }
    let input: Input = serde_json::from_value(value).map_err(|_| Error::Inputs)?;
    if input.schema != 1
        || [
            input.property_plan_sha256,
            input.property_file_sha256,
            input.spent_assertion_sha256,
            input.property_manifest_sha256,
            input.executable_sha256,
            input.material_sha256,
        ]
        .contains(&[0; 32])
        || input.material_sha256 != <[u8; 32]>::from(Sha256::digest(&material.bytes))
    {
        return Err(Error::Inputs);
    }
    Ok(input)
}

struct Derived {
    selection: Vec<u8>,
    host: Vec<u8>,
    document: Option<Vec<u8>>,
}

fn derive(
    input: &Input,
    material: &Snapshot,
    archive: &Snapshot,
    now: u64,
    action: Action,
) -> Result<Derived, Error> {
    let (selection, document) = input.baseline.readback(|before| {
        material::with_review(
            &material.bytes,
            &archive.bytes,
            input.gateway,
            input.expires_at_utc_seconds,
            &before,
            now,
            |review| {
                let selection = serde_json::to_vec(&Selection {
                    schema: 2,
                    property_plan_sha256: input.property_plan_sha256,
                    property_file_sha256: input.property_file_sha256,
                    spent_assertion_sha256: input.spent_assertion_sha256,
                    material_sha256: input.material_sha256,
                    proposal_sha256: Sha256::digest(review.proposal().private_record().as_bytes())
                        .into(),
                    expires_at_utc_seconds: input.expires_at_utc_seconds,
                })
                .map_err(|_| Error::Inputs)?;
                let document = match action {
                    Action::Preview => Some(preview::render(&review)?),
                    Action::Prepare => None,
                };
                Ok((selection, document))
            },
        )
        .map_err(|_| Error::Inputs)?
    })?;
    let host = replacement_host::encode_preparation(
        input.executable_sha256,
        input.executable_cdhash.clone(),
        input.property_manifest_sha256,
        Sha256::digest(&selection).into(),
    )
    .map_err(|_| Error::Inputs)?;
    Ok(Derived {
        selection,
        host,
        document,
    })
}

fn process(
    parent: &File,
    mut clock: impl FnMut() -> Result<u64, Error>,
    action: Action,
) -> Result<Option<String>, Error> {
    let identity = directory(parent)?;
    let prior = match action {
        Action::Prepare => {
            absent(parent, SELECTION)?;
            absent(parent, HOST)?;
            None
        }
        Action::Preview => {
            absent(parent, preview::NAME)?;
            Some((
                Snapshot::read(parent, SELECTION, LIMIT)?,
                Snapshot::read(parent, HOST, LIMIT)?,
            ))
        }
    };
    let preparation = Snapshot::read(parent, "preparation.json", LIMIT)?;
    let material = Snapshot::read(parent, "replacement-material.json", LIMIT)?;
    let archive = Snapshot::read(parent, "replacement.knxprod", 601_604)?;
    let input = decode(&preparation, &material, &archive)?;
    let now = clock()?;
    if now >= input.expires_at_utc_seconds {
        return Err(Error::Expired);
    }
    let mut last_time = now;
    let mut check_time = || {
        let current = clock()?;
        if current < last_time || current >= input.expires_at_utc_seconds {
            return Err(Error::Expired);
        }
        last_time = current;
        Ok(())
    };
    let Derived {
        selection,
        host,
        document,
    } = derive(&input, &material, &archive, now, action)?;
    if let Some((selected, published)) = &prior
        && (selected.bytes != selection || published.bytes != host)
    {
        return Err(Error::Changed);
    }
    let recheck = || {
        if directory(parent)? != identity {
            return Err(Error::Changed);
        }
        for snapshot in [&preparation, &material, &archive] {
            snapshot.recheck(parent)?;
        }
        if let Some((selected, published)) = &prior {
            selected.recheck(parent)?;
            published.recheck(parent)?;
        }
        Ok(())
    };
    recheck()?;
    check_time()?;
    if let Some(bytes) = document {
        // This file remains outside the service. It is never an input to
        // a challenge, a prepared selection or a command on the gateway.
        recheck()?;
        absent(parent, preview::NAME)?;
        write_new(parent, preview::NAME, &bytes)?;
        let document = Snapshot::read(parent, preview::NAME, preview::MAX_BYTES)?;
        if document.bytes != bytes {
            return Err(Error::Changed);
        }
        check_time()?;
        recheck()?;
        document.recheck(parent)?;
        let digest = sha256(&bytes);
        check_time()?;
        recheck()?;
        document.recheck(parent)?;
        return Ok(Some(digest));
    }
    absent(parent, SELECTION)?;
    absent(parent, HOST)?;
    // On any subsequent failure retain the partial selection as a blocker.
    // Never remove or replace an output, and publish the host record last.
    write_new(parent, SELECTION, &selection)?;
    let selected = Snapshot::read(parent, SELECTION, LIMIT)?;
    if selected.bytes != selection {
        return Err(Error::Changed);
    }
    recheck()?;
    selected.recheck(parent)?;
    check_time()?;
    write_new(parent, HOST, &host)?;
    recheck()?;
    selected.recheck(parent)?;
    let published = Snapshot::read(parent, HOST, LIMIT)?;
    if published.bytes != host {
        return Err(Error::Changed);
    }
    check_time()?;
    Ok(None)
}

fn current() -> Result<File, Error> {
    if geteuid().as_raw() == 0 {
        return Err(Error::OperatorRequired);
    }
    open(
        ".",
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|_| Error::Inputs)
}

fn now() -> Result<u64, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(|_| Error::Expired)
}

pub fn run(arguments: Vec<OsString>) -> Result<(), Error> {
    if !matches!(arguments.as_slice(),[argument] if argument=="--prepare-review") {
        return Err(Error::Arguments);
    }
    process(&current()?, now, Action::Prepare).map(|_| ())
}

pub fn run_preview() -> Result<String, Error> {
    process(&current()?, now, Action::Preview)?.ok_or(Error::Output)
}

#[cfg(test)]
pub(crate) fn fixture(
    parent: &File,
    clock: impl FnMut() -> Result<u64, Error>,
) -> Result<(), Error> {
    process(parent, clock, Action::Prepare).map(|_| ())
}

#[cfg(test)]
pub(crate) fn preview_fixture(
    parent: &File,
    clock: impl FnMut() -> Result<u64, Error>,
) -> Result<String, Error> {
    process(parent, clock, Action::Preview)?.ok_or(Error::Output)
}
