// SPDX-License-Identifier: Apache-2.0
//! Read the six files left by the Task-153 property service after cleanup.
//! File format from Task-020 guard at de571a6. No recovery or route release.
use super::{
    Digest, Error, File, Mode, OFlag, REJECT, Sha256, Spent, macos_config, openat,
    private_directory, snapshot, unique_json,
};
use crate::ConfiguredPlan;
use serde::Deserialize;
use std::{io::Read, os::unix::fs::MetadataExt};
use task152_passkey_prototype::guard::{MAX_JOURNAL_RECORD_BYTES, PlanInput};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Intent {
    schema: u8,
    plan: PlanInput,
    plan_digest: [u8; 32],
    approval_id: [u8; 16],
    consumed_at_utc_seconds: u64,
    physical_state: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    plan_digest: [u8; 32],
    state: String,
    at_utc_seconds: u64,
}

const STEPS: [(&str, &str); 4] = [
    ("desired-readback", "DESIRED_READBACK_VERIFIED"),
    ("restore-intent", "RESTORE_OUTCOME_UNKNOWN"),
    ("complete", "RESTORED_VERIFIED"),
    ("cleanup", "DEVICE_AND_GATEWAY_CLEANUP_CONFIRMED"),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// The original writer used create_new with the service umask in a 0700
// directory. Its files can be 0644. Reject any non-owner write permission.
fn read(dir: &File, name: &str, hash: &mut Sha256) -> Result<Vec<u8>, Error> {
    let file = File::from(
        openat(
            dir,
            name,
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| REJECT)?,
    );
    let before = file.metadata().map_err(|_| REJECT)?;
    if !before.is_file()
        || before.uid() != nix::unistd::geteuid().as_raw()
        || before.nlink() != 1
        || before.mode() & 0o7133 != 0
        || before.len() > MAX_JOURNAL_RECORD_BYTES as u64
    {
        return Err(REJECT);
    }
    macos_config::no_granting_acl(&file).map_err(|_| REJECT)?;
    let mut bytes = Vec::new();
    (&file)
        .take(MAX_JOURNAL_RECORD_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| REJECT)?;
    let after = file.metadata().map_err(|_| REJECT)?;
    if bytes.len() as u64 != before.len()
        || before.len() != after.len()
        || before.ctime() != after.ctime()
        || before.ctime_nsec() != after.ctime_nsec()
    {
        return Err(REJECT);
    }
    hash.update(name.as_bytes());
    hash.update([0]);
    hash.update(Sha256::digest(&bytes));
    Ok(bytes)
}

#[derive(PartialEq, Eq)]
pub(super) struct History {
    pub(super) gateway: std::net::SocketAddrV4,
    pub(super) target: String,
    pub(super) property_file: [u8; 32],
    pub(super) digest: [u8; 32],
}

// Only the one previously approved switch and gateway can use this flow.
// The plan digest pins the previous descriptor evidence. A fresh serial and
// application check is required separately before any physical operation.
pub(super) fn checked_history(parent: &File, spent: &Spent, now: u64) -> Result<History, Error> {
    let plan_bytes = snapshot(parent, "write-plan.json")?;
    let input: PlanInput = unique_json(&plan_bytes).map_err(|_| REJECT)?;
    let gateway: std::net::SocketAddrV4 = input.route.gateway.parse().map_err(|_| REJECT)?;
    let target = input.route.target.clone();
    if input.route.bus_path != "knxnetip-udp"
        || input.route.gateway != gateway.to_string()
        || gateway.port() == 0
        || gateway.ip().is_unspecified()
        || gateway.ip().is_multicast()
        || gateway.ip().is_broadcast()
        || spent.expires_at_utc_seconds > input.expires_at_utc_seconds
    {
        return Err(REJECT);
    }
    let operation = hex(&Sha256::digest(input.operation_id.as_bytes()));
    let configured = ConfiguredPlan::new(input).map_err(|_| REJECT)?;
    if configured.digest() != spent.plan_digest {
        return Err(REJECT);
    }
    let dir = private_directory(parent, "execution")?;
    // The six distinct required names below must exhaust the directory.
    // A remaining unresolved-route marker or unrelated file quarantines it.
    let mut entries = rustix::fs::Dir::read_from(&dir).map_err(|_| REJECT)?;
    let mut count = 0;
    while let Some(entry) = entries.read() {
        if !matches!(
            entry.map_err(|_| REJECT)?.file_name().to_bytes(),
            b"." | b".."
        ) {
            count += 1;
            if count > 6 {
                return Err(REJECT);
            }
        }
    }
    if count != 6 {
        return Err(REJECT);
    }
    let mut hash = Sha256::new();
    hash.update(b"task027_property_history.v1\0");
    hash.update(Sha256::digest(&plan_bytes));
    let grant = &spent.assertion_sha256[..16];
    let name = format!("{}-consumed-grant.json", hex(grant));
    let consumed: String = unique_json(&read(&dir, &name, &mut hash)?).map_err(|_| REJECT)?;
    if grant == [0; 16] || consumed != hex(&spent.plan_digest) {
        return Err(REJECT);
    }
    let mut load = |suffix: &str| read(&dir, &format!("{operation}-{suffix}.json"), &mut hash);
    let intent: Intent = unique_json(&load("intent")?).map_err(|_| REJECT)?;
    if intent.schema != 1
        || intent.approval_id != grant
        || intent.plan_digest != spent.plan_digest
        || intent.physical_state != "UNKNOWN_UNTIL_VERIFIED_RESTORED"
        || intent.consumed_at_utc_seconds < spent.verified_at_utc_seconds
        || intent.consumed_at_utc_seconds >= spent.expires_at_utc_seconds
        || ConfiguredPlan::new(intent.plan)
            .map_err(|_| REJECT)?
            .digest()
            != spent.plan_digest
    {
        return Err(REJECT);
    }
    // Expiry gates the start. An already-started restoration can finish later.
    let mut last = intent.consumed_at_utc_seconds;
    for (suffix, state) in STEPS {
        let record: Record = unique_json(&load(suffix)?).map_err(|_| REJECT)?;
        if record.schema != 1
            || record.state != state
            || record.plan_digest != spent.plan_digest
            || record.at_utc_seconds < last
            || record.at_utc_seconds > now
        {
            return Err(REJECT);
        }
        last = record.at_utc_seconds;
    }
    Ok(History {
        gateway,
        target,
        property_file: Sha256::digest(plan_bytes).into(),
        digest: hash.finalize().into(),
    })
}
