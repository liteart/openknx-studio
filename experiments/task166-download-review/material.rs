// SPDX-License-Identifier: Apache-2.0
//! Rebuild only the selected temporary toggle. No caller-supplied file,
//! starting bytes, authorization key, executable steps or arbitrary payloads.
use super::{
    Digest, Error, File, Mode, OFlag, OperatorReview, ProposalScope, REJECT, Readback, Reviewed,
    RouteLease, Sha256, Source, macos_config, openat, snapshot, unique_json,
};
use knust::protocol::{GroupAddress, IndividualAddress, dpt::DptType};
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256, GlassLiteBinding,
    glass_lite_plan::{DownloadProposal, Plan, Target, build_pinned},
    sha256,
};
use serde::Deserialize;
use std::{
    io::Read,
    net::SocketAddrV4,
    os::unix::fs::MetadataExt,
    sync::atomic::{AtomicBool, Ordering},
};

const ARCHIVE_BYTES: u64 = 601_604;

// Schema 1 has no purpose field. An explicit value, including null,
// must never silently fall back to a rehearsal.
#[derive(Default)]
enum Purpose {
    #[default]
    Rehearsal,
    Device,
}

fn explicit_purpose<'de, D: serde::Deserializer<'de>>(source: D) -> Result<Purpose, D::Error> {
    match String::deserialize(source)?.as_str() {
        "temporary_physical_replacement" => Ok(Purpose::Device),
        _ => Err(serde::de::Error::custom("replacement.invalid_purpose")),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    #[serde(default, deserialize_with = "explicit_purpose")]
    purpose: Purpose,
    schema: u8,
    operation_id: [u8; 16],
    individual: [u8; 3],
    group: [u8; 3],
    serial: [u8; 6],
    mask: u16,
    application: [u8; 5],
    direct_line_confirmed: bool,
    secure_required: bool,
    plan_sha256: String,
    installed_firmware: String,
    firmware_record_sha256: [u8; 32],
    effects: String,
    recovery: String,
}

pub(crate) struct Prepared {
    selection: [u8; 32],
    input: Input,
    plan: Plan,
    target: Target,
    gateway: SocketAddrV4,
    expires: u64,
    expected: [u8; 32],
}

// The product is larger than the configuration limit. Never relax that
// limit for JSON. Check the exact registered bytes before invoking the parser.
pub(super) fn archive(parent: &File) -> Result<Vec<u8>, Error> {
    let file = File::from(
        openat(
            parent,
            "replacement.knxprod",
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| REJECT)?,
    );
    let stamp = || {
        let m = file.metadata().map_err(|_| REJECT)?;
        if !m.is_file()
            || m.mode() & 0o7777 != 0o600
            || m.uid() != nix::unistd::geteuid().as_raw()
            || m.nlink() != 1
            || m.len() != ARCHIVE_BYTES
        {
            return Err(REJECT);
        }
        macos_config::no_granting_acl(&file).map_err(|_| REJECT)?;
        Ok((
            m.dev(),
            m.ino(),
            m.mtime(),
            m.mtime_nsec(),
            m.ctime(),
            m.ctime_nsec(),
        ))
    };
    let before = stamp()?;
    let mut bytes = Vec::with_capacity(ARCHIVE_BYTES as usize);
    (&file)
        .take(ARCHIVE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| REJECT)?;
    if before != stamp()?
        || bytes.len() as u64 != ARCHIVE_BYTES
        || sha256(&bytes) != GLASS_LITE_REGISTERED_SHA256
    {
        return Err(REJECT);
    }
    Ok(bytes)
}

pub(super) fn checked_files(
    parent: &File,
    expected: [u8; 32],
) -> Result<(Vec<u8>, Vec<u8>), Error> {
    let bytes = snapshot(parent, "replacement-material.json")?;
    if <[u8; 32]>::from(Sha256::digest(&bytes)) != expected
        || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
    {
        return Err(REJECT);
    }
    Ok((bytes, archive(parent)?))
}

fn parse(bytes: &[u8]) -> Result<Input, Error> {
    if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err(REJECT);
    }
    let input: Input = unique_json(bytes).map_err(|_| REJECT)?;
    match (&input.purpose, input.schema) {
        (Purpose::Rehearsal, 1) | (Purpose::Device, 2) => Ok(input),
        _ => Err(REJECT),
    }
}

pub(super) fn matching_purpose(parent: &File, pin: [u8; 32], device: bool) -> bool {
    snapshot(parent, "replacement-material.json").is_ok_and(|bytes| {
        <[u8; 32]>::from(Sha256::digest(&bytes)) == pin
            && parse(&bytes).is_ok_and(|input| matches!(input.purpose, Purpose::Device) == device)
    })
}

fn compile(
    bytes: &[u8],
    archive: &[u8],
    cancel: &AtomicBool,
) -> Result<(Input, Plan, Target), Error> {
    let input = parse(bytes)?;
    let [area, line, device] = input.individual;
    let address = IndividualAddress::try_new(area, line, device).map_err(|_| REJECT)?;
    if !input.direct_line_confirmed
        || input.secure_required
        || input.operation_id == [0; 16]
        || input.firmware_record_sha256 == [0; 32]
    {
        return Err(REJECT);
    }
    let target = Target {
        address: address.raw(),
        serial: input.serial,
        mask: input.mask,
        application: input.application,
        secure_required: input.secure_required,
    };
    let [main, middle, sub] = input.group;
    let binding = GlassLiteBinding {
        object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
        object_number: 0,
        group_address: GroupAddress::try_new(main, middle, sub).map_err(|_| REJECT)?,
        dpt: DptType::Switch,
        secure_required: input.secure_required,
    };
    let plan = build_pinned(archive, target, 3, &binding, cancel, &input.plan_sha256)
        .map_err(|_| Error::PlanMismatch)?;
    plan.review(&input.plan_sha256)
        .map_err(|_| Error::PlanMismatch)?;
    Ok((input, plan, target))
}

fn scope(input: &Input, gateway: SocketAddrV4, expires: u64) -> ProposalScope<'_> {
    ProposalScope {
        operation_id: input.operation_id,
        gateway,
        direct_line_confirmed: input.direct_line_confirmed,
        installed_firmware: &input.installed_firmware,
        firmware_record_sha256: input.firmware_record_sha256,
        effects_record_sha256: Sha256::digest(input.effects.as_bytes()).into(),
        recovery_record_sha256: Sha256::digest(input.recovery.as_bytes()).into(),
        expires_at_utc_seconds: expires,
    }
}

/// Pure local preparation. This creates no protected material, lease or authority.
fn propose(
    input: &Input,
    reviewed: &Reviewed<'_>,
    gateway: SocketAddrV4,
    expires: u64,
    before: &Readback<'_>,
    now: u64,
) -> Result<DownloadProposal, Error> {
    let selected = scope(input, gateway, expires);
    match input.purpose {
        Purpose::Rehearsal => reviewed.propose_replacement(selected, before, now),
        Purpose::Device => reviewed.propose_device_replacement(selected, before, now),
    }
    .map_err(|_| Error::PlanMismatch)
}

pub(super) fn with_review<T>(
    bytes: &[u8],
    archive: &[u8],
    gateway: SocketAddrV4,
    expires: u64,
    before: &Readback<'_>,
    now: u64,
    inspect: impl FnOnce(OperatorReview<'_>) -> T,
) -> Result<T, Error> {
    let (input, plan, target) = compile(bytes, archive, &AtomicBool::new(false))?;
    if target != before.target {
        return Err(Error::PlanMismatch);
    }
    let reviewed = plan
        .review(&input.plan_sha256)
        .map_err(|_| Error::PlanMismatch)?;
    let proposal = propose(&input, &reviewed, gateway, expires, before, now)?;
    let review = proposal
        .operator_review(&input.effects, &input.recovery)
        .map_err(|_| Error::PlanMismatch)?;
    Ok(inspect(review))
}

impl RouteLease {
    #[cfg(test)]
    pub(crate) fn prepared_fixture(
        parent: &File,
        now: u64,
        cancel: &AtomicBool,
    ) -> Result<(Self, Prepared), Error> {
        Self::selected_fixture(parent, now)?.prepare(cancel)
    }

    pub(super) fn prepare(self, cancel: &AtomicBool) -> Result<(Self, Prepared), Error> {
        let (hash, expected, expires, selection) = match self.source {
            Source::Protected {
                material,
                proposal,
                expires,
                file,
            } => (material, proposal, expires, file),
            #[cfg(test)]
            Source::Synthetic => return Err(REJECT),
        };
        if cancel.load(Ordering::Acquire) {
            return Err(REJECT);
        }
        let (bytes, archive) = checked_files(&self.parent, hash)?;
        let (input, plan, target) = compile(&bytes, &archive, cancel)?;
        let (gateway, prior) = self.route();
        if IndividualAddress::from_raw(target.address).to_string() != prior
            || (matches!(input.purpose, Purpose::Device)
                && (!gateway.ip().is_private() || gateway.port() != 3671))
        {
            return Err(REJECT);
        }
        let prepared = Prepared {
            selection,
            input,
            plan,
            target,
            gateway,
            expires,
            expected,
        };
        prepared.reviewed()?;
        if cancel.load(Ordering::Acquire) {
            return Err(REJECT);
        }
        Ok((self, prepared))
    }
}

impl Prepared {
    /// Digest in the locked selection. A connection check cannot observe
    /// the device or reconstruct a new proposal from the expected bytes.
    pub(crate) fn selected_proposal_sha256(&self) -> [u8; 32] {
        self.expected
    }

    pub(crate) fn is_device_replacement(&self) -> bool {
        matches!(self.input.purpose, Purpose::Device)
    }

    pub(super) fn matches(&self, lease: &RouteLease) -> bool {
        let (gateway, _) = lease.route();
        gateway == self.gateway
            && matches!(lease.source, Source::Protected {file, ..} if self.selection == file)
    }

    pub(crate) fn target(&self) -> Target {
        self.target
    }

    pub(crate) fn reviewed(&self) -> Result<Reviewed<'_>, Error> {
        self.plan
            .review(&self.input.plan_sha256)
            .map_err(|_| Error::PlanMismatch)
    }

    pub(crate) fn scope(&self) -> ProposalScope<'_> {
        scope(&self.input, self.gateway, self.expires)
    }

    // The input schema has no field for a stored image. A trusted caller
    // supplies the separate readback, whose digest must reproduce the pin.
    pub(crate) fn proposal(
        &self,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<DownloadProposal, Error> {
        let proposal = propose(
            &self.input,
            &self.reviewed()?,
            self.gateway,
            self.expires,
            before,
            now,
        )?;
        self.review(&proposal)?;
        Ok(proposal)
    }

    pub(crate) fn review<'a>(
        &'a self,
        proposal: &'a DownloadProposal,
    ) -> Result<OperatorReview<'a>, Error> {
        if self.is_device_replacement() != proposal.is_device_replacement()
            || <[u8; 32]>::from(Sha256::digest(proposal.private_record().as_bytes()))
                != self.expected
        {
            return Err(Error::PlanMismatch);
        }
        proposal
            .operator_review(&self.input.effects, &self.input.recovery)
            .map_err(|_| Error::PlanMismatch)
    }
}
