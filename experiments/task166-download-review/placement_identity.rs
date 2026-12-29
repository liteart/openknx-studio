// SPDX-License-Identifier: Apache-2.0
//! Check both installed images and the enrolled operator without starting
//! either service. A successful comparison never leaves a host capability.
use super::{DENIED, Error, match_bytes, parse_manifest};
use std::net::SocketAddrV4;

pub(crate) fn operator(previous: &[u8]) -> Result<u32, Error> {
    if previous.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(DENIED);
    }
    let prior = parse_manifest(previous)?;
    if prior.operator_uid != prior.agent_uid || prior.operator_gid == 0 {
        return Err(Error::OperatorPolicyRejected);
    }
    Ok(prior.operator_uid)
}

pub(crate) struct Observed {
    pub(crate) uid: u32,
    pub(crate) gid: u32,
    pub(crate) acl: String,
    pub(crate) current: [u8; 32],
    pub(crate) prior: [u8; 32],
}

impl Observed {
    pub(crate) fn check(
        &self,
        host: &[u8],
        previous: &[u8],
        selection: [u8; 32],
        plan: [u8; 32],
        gateway: SocketAddrV4,
    ) -> Result<(), Error> {
        match_bytes(host, previous, selection, plan, gateway)?
            .compare(self.current, self.prior, self.uid, self.gid, &self.acl)
            .map(|_| ())
    }
}

#[cfg(not(test))]
pub(crate) fn installed(host: &[u8], previous: &[u8]) -> Result<Observed, Error> {
    use crate::service_upgrade::verify_installed_image;
    use nix::unistd::{Uid, User};
    use std::path::Path;

    let uid = operator(previous)?;
    let prior = parse_manifest(previous)?;
    let pins = super::parse_pins(host)?;
    let check = |path: &str, hash, cdhash: &str| {
        verify_installed_image(Path::new(path), hash, cdhash)
            .map_err(|_| Error::RunningImageRejected)
    };
    check(
        super::EXECUTABLE,
        pins.executable_sha256,
        &pins.executable_cdhash,
    )?;
    check(
        super::super::EXECUTABLE,
        prior.executable_sha256,
        &prior.executable_cdhash,
    )?;
    let user = User::from_uid(Uid::from_raw(uid))
        .map_err(|_| Error::OperatorPolicyRejected)?
        .ok_or(Error::OperatorPolicyRejected)?;
    let acl = crate::provisioning::native_operator_acl_uuid(user.uid.as_raw())
        .map_err(|_| Error::OperatorPolicyRejected)?;
    Ok(Observed {
        uid: user.uid.as_raw(),
        gid: user.gid.as_raw(),
        acl,
        current: pins.executable_sha256,
        prior: prior.executable_sha256,
    })
}
