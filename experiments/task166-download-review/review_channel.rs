// SPDX-License-Identifier: Apache-2.0
//! One private application review on an already accepted operator socket.
//! No listener, plan selection, enrollment, property operation or dispatch.
use super::{
    Error, ExpectedOperator, MAX_FRAME, SESSION_TIMEOUT, getegid, geteuid, now, read_exact,
    remaining, require_operator_peer, unique_json, write_reply,
};
use crate::root_passkey::replacement::{step_journal::StepJournal, successor::RouteLease};
use knx_selected_product_parser::glass_lite_plan::{
    OperatorReview, ProposalScope, Readback, Reviewed,
};
use std::{io::Read, os::unix::net::UnixStream, time::Instant};

pub(crate) struct Operator {
    stream: UnixStream,
    deadline: Instant,
    #[cfg(test)]
    pub(crate) interrupt_receipt: bool,
}

impl Operator {
    /// Policy comes from the qualified host, never from a request.
    pub(crate) fn accept(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
            return Err(Error::RootServiceRequired);
        }
        Self::admit(stream, policy)
    }

    #[cfg(test)]
    pub(crate) fn synthetic(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        Self::admit(stream, policy)
    }

    fn admit(stream: UnixStream, policy: &ExpectedOperator) -> Result<Self, Error> {
        let peer = require_operator_peer(&stream, policy)?;
        if !policy.permits_assertion(&peer) {
            return Err(Error::OperatorPeerDenied);
        }
        crate::macos_service::prepare_accepted_stream(&stream).map_err(|_| Error::Io)?;
        let deadline = Instant::now()
            .checked_add(SESSION_TIMEOUT)
            .ok_or(Error::Timeout)?;
        let mut session = Self {
            stream,
            deadline,
            #[cfg(test)]
            interrupt_receipt: false,
        };
        let request: serde_json::Value =
            unique_json(&session.read_body()?).map_err(|_| Error::InvalidRequest)?;
        if request != serde_json::json!({"schema": 1, "operation": "begin_replacement"}) {
            return Err(Error::InvalidRequest);
        }
        Ok(session)
    }

    fn read_body(&mut self) -> Result<Vec<u8>, Error> {
        let mut size = [0; 4];
        read_exact(&mut self.stream, &mut size, self.deadline)?;
        let len = u32::from_be_bytes(size) as usize;
        if len == 0 || len > MAX_FRAME {
            return Err(Error::InvalidFrame);
        }
        let mut body = vec![0; len];
        read_exact(&mut self.stream, &mut body, self.deadline)?;
        Ok(body)
    }

    fn reply(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let value = unique_json(bytes).map_err(|_| Error::InvalidFrame)?;
        write_reply(&mut self.stream, &value, self.deadline)
    }

    /// Only the host can supply the lease, review and observations. Consume
    /// the socket and verify the sole submission before returning a journal.
    pub(crate) fn review<'p>(
        mut self,
        lease: RouteLease,
        review: OperatorReview<'_>,
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
    ) -> Result<StepJournal<'p>, Error> {
        remaining(self.deadline)?;
        let (pending, ready) = lease
            .present(review, reviewed, scope, before, now()?)
            .map_err(|_| Error::VerificationFailed)?;
        self.reply(&ready)?;
        let body = self.read_body()?;
        // No pipelined or second credential. The page bridge closes its
        // write half after the submission while awaiting the receipt.
        self.stream
            .set_read_timeout(Some(remaining(self.deadline)?))
            .map_err(|_| Error::Io)?;
        if self.stream.read(&mut [0]).map_err(|_| Error::Io)? != 0 {
            return Err(Error::InvalidFrame);
        }
        remaining(self.deadline)?;
        let (journal, receipt) = pending
            .submit(&body, reviewed, scope, before, now()?)
            .map_err(|_| Error::VerificationFailed)?;
        // A lost receipt cannot reopen the durable reservation. A failed
        // send or timeout drops the journal without handing it to dispatch.
        #[cfg(test)]
        if self.interrupt_receipt {
            self.stream
                .shutdown(std::net::Shutdown::Write)
                .map_err(|_| Error::Io)?;
        }
        self.reply(&receipt)?;
        remaining(self.deadline)?;
        Ok(journal)
    }
}
