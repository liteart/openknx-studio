// SPDX-License-Identifier: Apache-2.0
//! Installed inputs shared by the check-only command and protected admission.
use super::{
    Deserialize, Digest, Error, ExpectedOperator, OsString, Sha256, parse_manifest, unique_json,
    valid_code_pins,
};
use crate::root_passkey::replacement::successor::RouteLease;
#[cfg(not(test))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(not(test))]
const EXECUTABLE: &str = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement";
const DENIED: Error = Error::ManifestRejected;

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    schema: u8,
    executable_sha256: [u8; 32],
    executable_cdhash: String,
    property_manifest_sha256: [u8; 32],
    selection_sha256: [u8; 32],
}

/// Encode the actual host schema without qualifying any installed input.
pub(crate) fn encode_preparation(
    executable_sha256: [u8; 32],
    executable_cdhash: String,
    property_manifest_sha256: [u8; 32],
    selection_sha256: [u8; 32],
) -> Result<Vec<u8>, Error> {
    if property_manifest_sha256 == [0; 32] || selection_sha256 == [0; 32] {
        return Err(DENIED);
    }
    let bytes = serde_json::to_vec(&Pins {
        schema: 1,
        executable_sha256,
        executable_cdhash,
        property_manifest_sha256,
        selection_sha256,
    })
    .map_err(|_| DENIED)?;
    parse_pins(&bytes)?;
    Ok(bytes)
}

// Only a successful comparison of the protected inputs and the observed
// identities can produce this token. A snapshot alone carries no admission.
pub(crate) struct Qualified {
    pub(crate) host: [u8; 32],
    pub(crate) prior: [u8; 32],
    pub(crate) account: (u32, u32),
    _private: (),
}

struct Matched {
    prior_digest: [u8; 32],
    host_digest: [u8; 32],
    operator: ExpectedOperator,
    acl: String,
    executable: [u8; 32],
    cdhash: String,
    prior_executable: [u8; 32],
}

#[cfg(not(test))]
fn clock() -> Result<u64, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(|_| Error::PlanRejected)
}

fn parse_pins(bytes: &[u8]) -> Result<Pins, Error> {
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(DENIED);
    }
    let pins: Pins = unique_json(bytes).map_err(|_| DENIED)?;
    if pins.schema != 1
        || !valid_code_pins(&pins.executable_sha256, &pins.executable_cdhash)
        || pins.executable_cdhash.bytes().all(|b| b == b'0')
    {
        return Err(DENIED);
    }
    Ok(pins)
}

fn match_inputs(lease: &mut RouteLease, now: u64) -> Result<Matched, Error> {
    let inputs = lease.host_inputs(now).map_err(|_| Error::PlanRejected)?;
    match_bytes(
        &inputs.host,
        &inputs.prior,
        inputs.selection,
        inputs.plan,
        lease.route().0,
    )
}

fn match_bytes(
    host: &[u8],
    previous: &[u8],
    selection: [u8; 32],
    plan: [u8; 32],
    gateway: std::net::SocketAddrV4,
) -> Result<Matched, Error> {
    if previous.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(DENIED);
    }
    let pins = parse_pins(host)?;
    if pins.selection_sha256 != selection
        || pins.property_manifest_sha256 != <[u8; 32]>::from(Sha256::digest(previous))
    {
        return Err(DENIED);
    }
    // The historical manifest describes the spent operation. Never turn it
    // back into an executable property plan or change its expiration time.
    let prior = parse_manifest(previous)?;
    if prior.plan_digest != plan
        || prior.gateway != gateway.to_string()
        || prior.executable_sha256 == pins.executable_sha256
    {
        return Err(DENIED);
    }
    if prior.operator_uid != prior.agent_uid || prior.operator_gid == 0 {
        return Err(Error::OperatorPolicyRejected);
    }
    let operator = ExpectedOperator::same_account(prior.operator_uid, prior.operator_gid)
        .map_err(|_| Error::OperatorPolicyRejected)?;
    Ok(Matched {
        prior_digest: pins.property_manifest_sha256,
        host_digest: Sha256::digest(host).into(),
        operator,
        acl: prior.operator_acl_uuid,
        executable: pins.executable_sha256,
        cdhash: pins.executable_cdhash,
        prior_executable: prior.executable_sha256,
    })
}

impl Matched {
    fn compare(
        &self,
        current: [u8; 32],
        prior: [u8; 32],
        uid: u32,
        gid: u32,
        acl: &str,
    ) -> Result<Qualified, Error> {
        if current != self.executable || prior != self.prior_executable {
            return Err(Error::RunningImageRejected);
        }
        if uid != self.operator.uid() || gid != self.operator.gid() || acl != self.acl {
            return Err(Error::OperatorPolicyRejected);
        }
        Ok(Qualified {
            host: self.host_digest,
            prior: self.prior_digest,
            account: (uid, gid),
            _private: (),
        })
    }
}

#[cfg(not(test))]
pub(super) struct Startup {
    pub(super) lease: RouteLease,
    pub(super) material: crate::root_passkey::replacement::successor::material::Prepared,
    pub(super) operator: ExpectedOperator,
    pub(super) acl: String,
}

#[cfg(not(test))]
pub(super) fn qualify(cancel: &std::sync::atomic::AtomicBool) -> Result<Startup, Error> {
    use super::{Path, STORE, Uid, User, macos_config, verify_running_image};
    use std::{os::unix::fs::PermissionsExt, sync::atomic::Ordering};
    if super::geteuid().as_raw() != 0 || super::getegid().as_raw() != 0 {
        return Err(Error::RootRequired);
    }
    if cancel.load(Ordering::Acquire) {
        return Err(Error::PlanRejected);
    }
    if std::env::current_exe().map_err(|_| Error::InstallationUnavailable)? != Path::new(EXECUTABLE)
        || std::fs::symlink_metadata(STORE)
            .map_err(|_| Error::InstallationUnavailable)?
            .permissions()
            .mode()
            & 0o7777
            != 0o711
    {
        return Err(Error::InstallationUnavailable);
    }
    let parent = macos_config::checked_directory(Path::new(STORE))
        .map_err(|_| Error::InstallationUnavailable)?;
    let host =
        macos_config::read_checked_leaf(&parent, std::ffi::OsStr::new("replacement-host.json"))
            .map_err(|_| DENIED)?;
    let pins = parse_pins(host.as_bytes())?;
    verify_running_image(&pins.executable_cdhash)?;
    let hash = |path: &str| {
        macos_config::hash_installed_service(Path::new(path))
            .map_err(|_| Error::InstallationUnavailable)
    };
    let current = hash(EXECUTABLE)?;
    if current != pins.executable_sha256 {
        return Err(Error::RunningImageRejected);
    }
    let started = clock()?;
    let (mut lease, material) =
        RouteLease::acquire(started, cancel).map_err(|_| Error::PlanRejected)?;
    lease
        .check_store(&parent)
        .map_err(|_| Error::InstallationUnavailable)?;
    let matched = match_inputs(&mut lease, clock()?)?;
    if matched.host_digest != <[u8; 32]>::from(Sha256::digest(host.as_bytes()))
        || matched.cdhash != pins.executable_cdhash
    {
        return Err(DENIED);
    }
    let prior = hash(super::EXECUTABLE)?;
    let user = User::from_uid(Uid::from_raw(matched.operator.uid()))
        .map_err(|_| Error::OperatorPolicyRejected)?
        .ok_or(Error::OperatorPolicyRejected)?;
    let acl = crate::provisioning::native_operator_acl_uuid(user.uid.as_raw())
        .map_err(|_| Error::OperatorPolicyRejected)?;
    let token = matched.compare(current, prior, user.uid.as_raw(), user.gid.as_raw(), &acl)?;
    lease
        .bind_host(token, clock()?)
        .map_err(|_| Error::PlanRejected)?;
    if cancel.load(Ordering::Acquire) {
        return Err(Error::PlanRejected);
    }
    Ok(Startup {
        lease,
        material,
        operator: matched.operator,
        acl,
    })
}

pub fn run(args: Vec<OsString>) -> Result<(), Error> {
    if !matches!(args.as_slice(),[arg] if arg=="--check-replacement") {
        return Err(Error::Arguments);
    }
    if super::geteuid().as_raw() != 0 || super::getegid().as_raw() != 0 {
        return Err(Error::RootRequired);
    }
    #[cfg(not(test))]
    {
        let startup = qualify(&std::sync::atomic::AtomicBool::new(false))?;
        if !super::socket_access::valid_acl_uuid(&startup.acl) {
            return Err(Error::OperatorPolicyRejected);
        }
        startup
            .lease
            .check_handler(
                clock()?,
                (startup.operator.uid(), startup.operator.gid()),
                &startup.material,
            )
            .map_err(|_| Error::PlanRejected)
    }
    #[cfg(test)]
    {
        Err(Error::InstallationUnavailable)
    }
}

#[cfg(test)]
pub(crate) fn fixture(
    lease: &mut RouteLease,
    now: u64,
    uid: u32,
    gid: u32,
) -> Result<ExpectedOperator, Error> {
    let matched = match_inputs(lease, now)?;
    if matched.host_digest == [0; 32] || matched.cdhash != "a".repeat(40) {
        return Err(Error::RunningImageRejected);
    }
    let token = matched.compare(
        [8; 32],
        [7; 32],
        uid,
        gid,
        "{00000000-0000-4000-8000-000000000001}",
    )?;
    lease
        .bind_host(token, now)
        .map_err(|_| Error::PlanRejected)?;
    Ok(matched.operator)
}
