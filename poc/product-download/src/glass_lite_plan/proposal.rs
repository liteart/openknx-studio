//! Private, immutable candidate for the operator. No authority or I/O.
use super::{
    Purpose, Readback, ReadbackError, ReadbackLoadState, ReadbackOutcome, ReadbackStage, Reviewed,
    Step, hex, render,
};
use crate::sha256;
use knust::protocol::IndividualAddress;
use sha2::{Digest, Sha256};
use std::net::SocketAddrV4;

/// Protected configuration must supply these facts. Fingerprints reference
/// private evidence, never passwords, raw bus credentials or grant tokens.
/// The only supported topology here is the direct line. A caller must still
/// qualify current path capacity through the fork at execution time.
#[derive(Clone, Copy)]
pub struct ProposalScope<'a> {
    pub operation_id: [u8; 16],
    pub gateway: SocketAddrV4,
    pub direct_line_confirmed: bool,
    /// Exact observed version and digest of its independently checked source.
    /// The caller must establish device identity, provenance and freshness.
    pub installed_firmware: &'a str,
    pub firmware_record_sha256: [u8; 32],
    pub effects_record_sha256: [u8; 32],
    pub recovery_record_sha256: [u8; 32],
    pub expires_at_utc_seconds: u64,
}

/// A proposal never grants permission. Its digest covers exactly the UTF-8
/// record shown to the operator, including the complete reviewed preview.
pub struct DownloadProposal {
    record: String,
    purpose: Purpose,
    digest: String,
    gateway: SocketAddrV4,
    address: IndividualAddress,
    effects: [u8; 32],
    recovery: [u8; 32],
    expires_at_utc_seconds: u64,
}

fn device_scope(gateway: SocketAddrV4, startup_seconds: u32) -> bool {
    gateway.ip().is_private() && gateway.port() == 3671 && startup_seconds == 3
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProposalError {
    Scope,
    Expired,
    Readback(ReadbackError),
    UnstableStart,
    AlreadyMatching,
    Changed,
    Evidence,
}
impl ProposalError {
    pub fn key(self) -> &'static str {
        match self {
            Self::Scope => "download_proposal.incomplete_scope",
            Self::Expired => "download_proposal.expired",
            Self::Readback(e) => e.key(),
            Self::UnstableStart => "download_proposal.unstable_start",
            Self::AlreadyMatching => "download_proposal.already_matching",
            Self::Changed => "download_proposal.changed",
            Self::Evidence => "download_proposal.evidence_invalid",
        }
    }
    pub fn english_fallback(self) -> &'static str {
        match self {
            Self::Scope => "The selected route, operation or evidence record is invalid.",
            Self::Expired => "The download proposal has expired.",
            Self::Readback(e) => e.english_fallback(),
            Self::UnstableStart => "The selected replacement requires three loaded objects.",
            Self::AlreadyMatching => "The starting image already matches the planned result.",
            Self::Changed => "The current scope or starting image differs from the proposal.",
            Self::Evidence => {
                "The effects or recovery text is invalid or differs from the proposal."
            }
        }
    }
}
impl std::fmt::Display for ProposalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.key(), self.english_fallback())
    }
}
impl std::error::Error for ProposalError {}

impl Reviewed<'_> {
    /// Compare observations anew. A caller-supplied summary or image hash
    /// cannot substitute for the five complete, target-bound spans.
    pub fn propose_replacement(
        &self,
        scope: ProposalScope<'_>,
        before: &Readback<'_>,
        now_utc_seconds: u64,
    ) -> Result<DownloadProposal, ProposalError> {
        self.propose_for_purpose(scope, before, now_utc_seconds, Purpose::Rehearsal)
    }

    /// Describe one selected physical replacement without establishing access,
    /// authenticating an operator or granting permission to execute any step.
    pub fn propose_device_replacement(
        &self,
        scope: ProposalScope<'_>,
        before: &Readback<'_>,
        now_utc_seconds: u64,
    ) -> Result<DownloadProposal, ProposalError> {
        self.propose_for_purpose(scope, before, now_utc_seconds, Purpose::DeviceReplacement)
    }

    fn propose_for_purpose(
        &self,
        scope: ProposalScope<'_>,
        before: &Readback<'_>,
        now_utc_seconds: u64,
        purpose: Purpose,
    ) -> Result<DownloadProposal, ProposalError> {
        let ip = scope.gateway.ip();
        if purpose == Purpose::DeviceReplacement
            && !device_scope(scope.gateway, self.0.startup_seconds)
        {
            return Err(ProposalError::Scope);
        }
        if scope.operation_id == [0; 16]
            || ip.is_unspecified()
            || ip.is_multicast()
            || ip.is_broadcast()
            || scope.gateway.port() == 0
            || !scope.direct_line_confirmed
            // Limit the display token, without interpreting vendor versions.
            || scope.installed_firmware.len() > 32
            || !scope.installed_firmware.bytes().any(|b| b.is_ascii_digit())
            || !scope.installed_firmware.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+' | b'_')
            })
            || scope.firmware_record_sha256 == [0; 32]
            || scope.effects_record_sha256 == [0; 32]
            || scope.recovery_record_sha256 == [0; 32]
        {
            return Err(ProposalError::Scope);
        }
        if now_utc_seconds >= scope.expires_at_utc_seconds {
            return Err(ProposalError::Expired);
        }
        let comparison = self
            .compare_readback(ReadbackStage::Before, before)
            .map_err(ProposalError::Readback)?;
        if before.load_states != [ReadbackLoadState::Loaded; 3] {
            return Err(ProposalError::UnstableStart);
        }
        if comparison.outcome != ReadbackOutcome::DifferentBefore {
            return Err(ProposalError::AlreadyMatching);
        }
        let heading = match purpose {
            Purpose::Rehearsal => "glass_lite_replacement.v1 proposal_only",
            Purpose::DeviceReplacement => "glass_lite_replacement.v2 physical_device",
        };
        let risks = match purpose {
            Purpose::Rehearsal => "",
            Purpose::DeviceReplacement => concat!(
                "risks=loss_of_existing_functions device_restart=true automatic_retry=false automatic_rollback=false quarantine_on_uncertainty=true\n",
                "approval_required=true access_established=false authorization=external_once required_level=0 recovery=operator_ets_only\n",
            ),
        };
        let preview = match purpose {
            Purpose::Rehearsal => self.0.preview().to_owned(),
            Purpose::DeviceReplacement => render(
                self.0.target,
                self.0.startup_seconds,
                self.0.group.raw(),
                &self.0.steps,
                purpose,
            ),
        };
        let record = format!(
            "{heading} id={} expires_utc_seconds={}\n\
             gateway={} path=knxnetip_udp_direct target={} profile=BE-GTL4Tx.01\n\
             installed_firmware={} firmware_record_sha256={}\n\
             purpose=temporary_toggle replace_all_links=true transmit_object=0 group={} feedback=false\n\
             recover=operator_ets_only automatic_retry=false automatic_rollback=false\n\
             effects_sha256={} recovery_sha256={}\n\
             before=loaded,loaded,loaded before_image_sha256={} planned_image_sha256={}\n\
             plan_sha256={}\n{risks}{}",
            hex(&scope.operation_id),
            scope.expires_at_utc_seconds,
            scope.gateway,
            IndividualAddress::from_raw(self.0.target.address),
            scope.installed_firmware,
            hex(&scope.firmware_record_sha256),
            self.0.group,
            hex(&scope.effects_record_sha256),
            hex(&scope.recovery_record_sha256),
            comparison.observed_image_sha256,
            comparison.planned_image_sha256,
            comparison.plan_sha256,
            preview,
        );
        Ok(DownloadProposal {
            purpose,
            digest: sha256(record.as_bytes()),
            gateway: scope.gateway,
            address: IndividualAddress::from_raw(self.0.target.address),
            effects: scope.effects_record_sha256,
            recovery: scope.recovery_record_sha256,
            expires_at_utc_seconds: scope.expires_at_utc_seconds,
            record,
        })
    }
}

/// Immutable private plain text for the operator. No grant, display or
/// claim about the origin, completeness or accuracy of either record.
pub struct OperatorReview<'a> {
    proposal: &'a DownloadProposal,
    effects: &'a str,
    recovery: &'a str,
}

impl OperatorReview<'_> {
    pub fn proposal(&self) -> &DownloadProposal {
        self.proposal
    }
    pub fn effects(&self) -> &str {
        self.effects
    }
    pub fn recovery(&self) -> &str {
        self.recovery
    }
}

// Permit LF, reject other control characters and explicit bidi controls.
fn hidden_control(c: char) -> bool {
    (c.is_control() && c != '\n')
        || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

impl DownloadProposal {
    /// Purpose binding only, never a device-operation permission.
    pub fn is_device_replacement(&self) -> bool {
        self.purpose == Purpose::DeviceReplacement
    }

    /// Return the same typed steps only after reconstructing this device
    /// proposal from complete current evidence. This is no execution capability.
    pub fn device_steps<'p>(
        &self,
        reviewed: &Reviewed<'p>,
        scope: ProposalScope<'_>,
        before: &Readback<'_>,
        now_utc_seconds: u64,
    ) -> Result<&'p [Step], ProposalError> {
        if !self.is_device_replacement() {
            return Err(ProposalError::Scope);
        }
        self.recheck(reviewed, scope, before, now_utc_seconds)?;
        Ok(&reviewed.0.steps)
    }

    /// Match raw UTF-8 without line ending conversion or trimming. Render
    /// the two fields separately as literal text, never as markup.
    pub fn operator_review<'a>(
        &'a self,
        effects: &'a str,
        recovery: &'a str,
    ) -> Result<OperatorReview<'a>, ProposalError> {
        for (text, expected) in [(effects, self.effects), (recovery, self.recovery)] {
            if text.len() > 8192
                || text.trim().is_empty()
                || text.chars().any(hidden_control)
                || <[u8; 32]>::from(Sha256::digest(text.as_bytes())) != expected
            {
                return Err(ProposalError::Evidence);
            }
        }
        Ok(OperatorReview {
            proposal: self,
            effects,
            recovery,
        })
    }

    /// The direct path and target already covered by the proposal digest.
    /// These values require fresh, independent qualification before use.
    pub fn route(&self) -> (SocketAddrV4, IndividualAddress) {
        (self.gateway, self.address)
    }

    pub fn expires_at_utc_seconds(&self) -> u64 {
        self.expires_at_utc_seconds
    }
    pub fn private_record(&self) -> &str {
        &self.record
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Reconstruct from the current evidence. A match confers no authority,
    /// authentication, one-use consumption, freshness or execution capability.
    pub fn recheck(
        &self,
        reviewed: &Reviewed<'_>,
        scope: ProposalScope<'_>,
        before: &Readback<'_>,
        now_utc_seconds: u64,
    ) -> Result<(), ProposalError> {
        let current = reviewed.propose_for_purpose(scope, before, now_utc_seconds, self.purpose)?;
        if current.record != self.record {
            return Err(ProposalError::Changed);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_scope_requires_rfc1918_standard_port_and_three_seconds() {
        for ip in [
            "10.0.0.1",
            "10.255.255.254",
            "172.16.0.1",
            "172.31.255.254",
            "192.168.0.1",
            "192.168.255.254",
        ] {
            assert!(device_scope(format!("{ip}:3671").parse().unwrap(), 3));
        }
        for gateway in [
            "0.0.0.0:3671",
            "127.0.0.1:3671",
            "169.254.1.1:3671",
            "172.15.0.1:3671",
            "172.32.0.1:3671",
            "192.0.2.1:3671",
            "100.64.0.1:3671",
            "8.8.8.8:3671",
            "224.0.23.12:3671",
            "255.255.255.255:3671",
            "192.168.1.1:0",
            "192.168.1.1:3672",
        ] {
            assert!(!device_scope(gateway.parse().unwrap(), 3));
        }
        for seconds in [0, 1, 2, 4, u32::MAX] {
            assert!(!device_scope("192.168.1.1:3671".parse().unwrap(), seconds));
        }
    }
}
