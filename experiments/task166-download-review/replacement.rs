// SPDX-License-Identifier: Apache-2.0
//! Temporary broker integration. No IPC or device dispatch.
use super::{
    CeremonySubject, Error, RequestChallengeResponse, RootPasskeyVerifier, VerifiedAssertionRecord,
};
use knx_selected_product_parser::glass_lite_plan::{
    DownloadProposal, ProposalScope, Readback, Reviewed,
};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

fn subject(proposal: &DownloadProposal) -> CeremonySubject {
    CeremonySubject {
        kind: "glass_lite_replacement.v1",
        digest: Sha256::digest(proposal.private_record().as_bytes()).into(),
        expires: proposal.expires_at_utc_seconds(),
    }
}

impl RootPasskeyVerifier {
    pub(crate) fn begin_replacement(
        &mut self,
        proposal: &DownloadProposal,
        now: u64,
    ) -> Result<RequestChallengeResponse, Error> {
        self.begin_subject(subject(proposal), now)
    }

    #[cfg(test)]
    pub(super) fn finish_replacement(
        &mut self,
        proposal: &DownloadProposal,
        response: &[u8],
        now: u64,
    ) -> Result<super::RootAssertionObservation, Error> {
        self.finish_subject(subject(proposal), response, now)
    }
}

/// Only the in-process verifier can issue this after a durable reservation.
/// No serialization, reconstruction from disk, or conversion to a property grant.
pub(crate) struct PersistedReplacement<'a> {
    proposal: &'a DownloadProposal,
    verified_at: u64,
    expires: u64,
    deadline: Instant,
}

impl RootPasskeyVerifier {
    pub(crate) fn persist_replacement<'a>(
        &mut self,
        proposal: &'a DownloadProposal,
        response: &[u8],
        now: u64,
    ) -> Result<PersistedReplacement<'a>, Error> {
        self.store_replacement(proposal, response, now, crate::assertion_store::persist)
    }

    #[cfg(test)]
    pub(super) fn synthetic_replacement<'a>(
        &mut self,
        proposal: &'a DownloadProposal,
        response: &[u8],
        now: u64,
        parent: &std::fs::File,
        interrupt: bool,
    ) -> Result<PersistedReplacement<'a>, Error> {
        self.store_replacement(proposal, response, now, |record| {
            let bytes = serde_json::to_vec(record).unwrap();
            if interrupt {
                crate::assertion_store::interrupt_synthetic_reservation(parent, &bytes)
            } else {
                crate::assertion_store::store_synthetic_record_for_test(parent, &bytes)
            }
        })
    }

    fn store_replacement<'a, F>(
        &mut self,
        proposal: &'a DownloadProposal,
        response: &[u8],
        now: u64,
        persist: F,
    ) -> Result<PersistedReplacement<'a>, Error>
    where
        F: FnOnce(&VerifiedAssertionRecord<'_>) -> Result<(), crate::assertion_store::Error>,
    {
        let pending = self.pending.as_ref().ok_or(Error::ChallengeUnavailable)?;
        let expires = pending.expires;
        let deadline = pending
            .started
            .checked_add(Duration::from_secs(expires - pending.issued));
        let Some(deadline) = deadline.filter(|limit| Instant::now() < *limit) else {
            self.cancel();
            return Err(Error::Expired);
        };
        self.finish_subject_with_store(
            subject(proposal),
            Some(proposal.private_record()),
            response,
            now,
            persist,
        )?;
        Ok(PersistedReplacement {
            proposal,
            verified_at: now,
            expires,
            deadline,
        })
    }
}

impl PersistedReplacement<'_> {
    /// Consume even on mismatch. Only pass the same freshly checked plan on
    /// to the internal continuation. The caller owns the route lock and I/O.
    pub(crate) fn consume<T>(
        self,
        reviewed: &Reviewed<'_>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
        proceed: impl FnOnce(&Reviewed<'_>) -> T,
    ) -> Result<T, Error> {
        if now < self.verified_at {
            return Err(Error::InvalidTime);
        }
        if now >= self.expires {
            return Err(Error::Expired);
        }
        self.proposal
            .recheck(reviewed, scope, before, now)
            .map_err(|_| Error::PlanMismatch)?;
        if Instant::now() >= self.deadline {
            return Err(Error::Expired);
        }
        Ok(proceed(reviewed))
    }
}
