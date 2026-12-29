// SPDX-License-Identifier: Apache-2.0
//! Exact, private operator files for offline placement. The preview and
//! baseline never enter the protected store.
use super::super::{
    Action, Error, HOST, Input, LIMIT, SELECTION, Selection, Snapshot, decode, derive,
    directory_for, preview, unique_json,
};
use knust::protocol::IndividualAddress;
use knx_selected_product_parser::sha256;
use sha2::{Digest, Sha256};
use std::fs::File;

const NAMES: [(&str, usize); 6] = [
    ("replacement.knxprod", 601_604),
    ("replacement-material.json", LIMIT),
    (SELECTION, LIMIT),
    (HOST, LIMIT),
    ("preparation.json", LIMIT),
    (preview::NAME, preview::MAX_BYTES),
];

pub(super) struct Set {
    owner: u32,
    directory: (u64, u64),
    files: [Snapshot; 6],
    pub(super) pin: String,
    pub(super) input: Input,
    pub(super) proposal: String,
    pub(super) preview: String,
}

impl Set {
    pub(super) fn load(
        parent: &File,
        owner: u32,
        now: u64,
        expected_pin: Option<&str>,
    ) -> Result<Self, Error> {
        if owner == 0 {
            return Err(Error::OperatorRequired);
        }
        let directory = directory_for(parent, owner)?;
        let mut records = Vec::with_capacity(NAMES.len());
        let mut digest = Sha256::new();
        digest.update(b"openknx-studio.review-files.v1\0");
        digest.update(owner.to_be_bytes());
        for (name, limit) in NAMES {
            let file = Snapshot::read_for(parent, name, limit, owner)?;
            digest.update(name.as_bytes());
            digest.update([0]);
            digest.update((file.bytes.len() as u64).to_be_bytes());
            digest.update(&file.bytes);
            records.push(file);
        }
        // Privileged placement never parses a substituted review. Ordinary
        // inspection establishes the pin without touching the protected store.
        let pin: String = digest
            .finalize()
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect();
        if expected_pin.is_some_and(|expected| expected != pin) {
            return Err(Error::Changed);
        }
        let files: [Snapshot; 6] = records.try_into().map_err(|_| Error::Inputs)?;
        let [archive, material, selection, host, baseline, page] = &files;
        let input = decode(baseline, material, archive)?;
        if now >= input.expires_at_utc_seconds {
            return Err(Error::Expired);
        }
        // Rendering requires a physical replacement. A valid rehearsal is
        // deliberately ineligible, even with a substituted HTML file.
        let expected = derive(&input, material, archive, now, Action::Preview)?;
        if expected.selection != selection.bytes
            || expected.host != host.bytes
            || expected.document.as_deref() != Some(page.bytes.as_slice())
        {
            return Err(Error::Changed);
        }
        let selected: Selection = unique_json(&selection.bytes).map_err(|_| Error::Inputs)?;
        let proposal = selected
            .proposal_sha256
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect();
        let preview = sha256(&page.bytes);
        let set = Self {
            owner,
            directory,
            files,
            pin,
            input,
            proposal,
            preview,
        };
        set.recheck(parent)?;
        Ok(set)
    }

    pub(super) fn recheck(&self, parent: &File) -> Result<(), Error> {
        if directory_for(parent, self.owner)? != self.directory {
            return Err(Error::Changed);
        }
        for file in &self.files {
            file.recheck(parent)?;
        }
        Ok(())
    }

    pub(super) fn destination(&self) -> Result<String, Error> {
        let [area, line, device] = self.input.baseline.individual;
        IndividualAddress::try_new(area, line, device)
            .map(|address| address.to_string())
            .map_err(|_| Error::Inputs)
    }

    pub(super) fn protected(&self) -> [&[u8]; 4] {
        let [archive, material, selection, host, _, _] = &self.files;
        [
            &archive.bytes,
            &material.bytes,
            &selection.bytes,
            &host.bytes,
        ]
    }
}
