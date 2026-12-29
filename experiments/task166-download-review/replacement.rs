// SPDX-License-Identifier: Apache-2.0
//! Typed verification only. No ledger access, grants, callbacks or IPC.
use super::{
    CeremonySubject, Error, RequestChallengeResponse, RootAssertionObservation, RootPasskeyVerifier,
};
use knx_selected_product_parser::glass_lite_plan::DownloadProposal;
use sha2::{Digest, Sha256};

fn subject(proposal: &DownloadProposal) -> CeremonySubject {
    CeremonySubject {
        kind: "glass_lite_replacement.v1",
        digest: Sha256::digest(proposal.private_record().as_bytes()).into(),
        expires: proposal.expires_at_utc_seconds(),
    }
}

impl RootPasskeyVerifier {
    pub(super) fn begin_replacement(
        &mut self,
        proposal: &DownloadProposal,
        now: u64,
    ) -> Result<RequestChallengeResponse, Error> {
        self.begin_subject(subject(proposal), now)
    }

    pub(super) fn finish_replacement(
        &mut self,
        proposal: &DownloadProposal,
        response: &[u8],
        now: u64,
    ) -> Result<RootAssertionObservation, Error> {
        self.finish_subject(subject(proposal), response, now)
    }
}
