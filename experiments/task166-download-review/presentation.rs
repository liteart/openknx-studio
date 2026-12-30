// SPDX-License-Identifier: Apache-2.0
//! Replacement-only ceremony bodies. The trusted host owns the session,
//! timestamps, observations and transport. The page cannot select a plan.
use super::{
    Error, OperatorReview, ProposalScope, Readback, RequestChallengeResponse, Reviewed, RouteLease,
    StepJournal, Successor, unique_json,
};
use serde::{Deserialize, Serialize};

const MAX_REPLY: usize = 65_536;
const MAX_POST: usize = 32_768;

#[derive(Serialize)]
struct Ready<'a> {
    schema: u8,
    status: &'static str,
    physical_authorization: bool,
    proposal: &'a str,
    proposal_digest: &'a str,
    effects: &'a str,
    recovery: &'a str,
    expires_at_utc_seconds: u64,
    options: RequestChallengeResponse,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    credential: serde_json::Value,
}

pub(crate) struct PendingPage<'a>(Successor<'a>);

impl RouteLease {
    /// Prepare one view from the very challenge that will verify the response.
    /// The selection, route and observed image must agree before display.
    pub(crate) fn present<'a>(
        self,
        review: OperatorReview<'a>,
        reviewed: &Reviewed<'_>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<(PendingPage<'a>, Vec<u8>), Error> {
        review
            .proposal()
            .recheck(reviewed, scope, before, now)
            .map_err(|_| Error::PlanMismatch)?;
        let (pending, options) = self.begin(review, now)?;
        let expires = pending
            .verifier
            .pending
            .as_ref()
            .ok_or(Error::ChallengeUnavailable)?
            .expires;
        let view = pending.review();
        let (schema, status) = if view.proposal().is_device_replacement() {
            (2, "device_replacement_ready")
        } else {
            (1, "replacement_ready")
        };
        let ready = serde_json::to_vec(&Ready {
            schema,
            status,
            physical_authorization: false,
            proposal: view.proposal().private_record(),
            proposal_digest: view.proposal().digest(),
            effects: view.effects(),
            recovery: view.recovery(),
            expires_at_utc_seconds: expires,
            options,
        })
        .map_err(|_| Error::ChallengeUnavailable)?;
        if ready.len() > MAX_REPLY {
            return Err(Error::ChallengeUnavailable);
        }
        Ok((PendingPage(pending), ready))
    }
}

impl PendingPage<'_> {
    pub(crate) fn limits(&self) -> Result<(std::time::Instant, u64), Error> {
        self.0.verifier.replacement_limits()
    }

    pub(crate) fn authentication_limits(&self) -> Result<(std::time::Instant, u64), Error> {
        self.0
            .verifier
            .pending
            .as_ref()
            .ok_or(Error::ChallengeUnavailable)?
            .authentication_limits()
    }

    pub(crate) fn check_device_page(
        &self,
        now: u64,
        account: (u32, u32),
        material: &super::material::Prepared,
    ) -> Result<(), Error> {
        if !self.0.review().proposal().is_device_replacement() {
            return Err(Error::PlanMismatch);
        }
        self.0.lease.check_handler(now, account, material)
    }

    /// Any submission consumes this session. A recorded assertion says
    /// nothing about dispatch, cleanup, readback or the functional effect.
    pub(crate) fn submit<'p>(
        self,
        body: &[u8],
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<(StepJournal<'p>, Vec<u8>), Error> {
        if body.len() > MAX_POST || body.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err(Error::InvalidResponse);
        }
        let submission: Submission = unique_json(body).map_err(|_| Error::InvalidResponse)?;
        if !submission.credential.is_object() {
            return Err(Error::InvalidResponse);
        }
        let credential =
            serde_json::to_vec(&submission.credential).map_err(|_| Error::InvalidResponse)?;
        let (schema, status) = if self.0.review().proposal().is_device_replacement() {
            (2, "device_replacement_recorded")
        } else {
            (1, "replacement_recorded")
        };
        let receipt = serde_json::to_vec(&serde_json::json!({
            "schema": schema, "status": status,
            "proposal_digest": self.0.review().proposal().digest(),
        }))
        .map_err(|_| Error::InvalidResponse)?;
        let journal = self.0.finish(&credential, reviewed, scope, before, now)?;
        Ok((journal, receipt))
    }
}
