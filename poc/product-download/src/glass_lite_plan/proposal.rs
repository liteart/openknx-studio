//! Private, immutable candidate for the operator. No authority or I/O.
use super::{
    Readback, ReadbackError, ReadbackLoadState, ReadbackOutcome, ReadbackStage, Reviewed, hex,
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
    digest: String,
    gateway: SocketAddrV4,
    address: IndividualAddress,
    effects: [u8; 32],
    recovery: [u8; 32],
    expires_at_utc_seconds: u64,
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
        let ip = scope.gateway.ip();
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
        let record = format!(
            "glass_lite_replacement.v1 proposal_only id={} expires_utc_seconds={}\n\
             gateway={} path=knxnetip_udp_direct target={} profile=BE-GTL4Tx.01\n\
             installed_firmware={} firmware_record_sha256={}\n\
             purpose=temporary_toggle replace_all_links=true transmit_object=0 group={} feedback=false\n\
             recover=operator_ets_only automatic_retry=false automatic_rollback=false\n\
             effects_sha256={} recovery_sha256={}\n\
             before=loaded,loaded,loaded before_image_sha256={} planned_image_sha256={}\n\
             plan_sha256={}\n{}",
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
            self.0.preview(),
        );
        Ok(DownloadProposal {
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
        let current = reviewed.propose_replacement(scope, before, now_utc_seconds)?;
        if current.record != self.record {
            return Err(ProposalError::Changed);
        }
        Ok(())
    }
}
