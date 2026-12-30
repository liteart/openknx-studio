// SPDX-License-Identifier: Apache-2.0
//! One independently compared, expired, pre-dispatch refusal. No grant loader.
#![forbid(unsafe_code)]
use super::super::super::{PRIOR, history, host_binding, identity, snapshot};
use super::super::failed_store::{Attempt, Original};
use super::{
    Failure, Observation, Pair, Time, checked_hex, hash, original_time, socket, source,
    source_error,
};
use crate::root_passkey::unique_json;
use nix::unistd::{getegid, geteuid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::{self, File},
    path::Path,
};

const BAD: Failure = Failure::Source;
const FILES: &str = "96b634f35b45cea8a8f31fcbb812a192690b7e445c6395b6a9819b0928dcc9ff";
const METADATA: &str = "8deca113e435618dca56b1451da9ab7d6b62793ed90e6d6821101a73cbce43a4";
const DIAGNOSTIC: &str = "e7753fc90db41a9b8b490a37521bd3f60dfc2f8069a88a682f0e2e22a8c6adb0";
const SPENT: &str = "71d2201994d7016f3a5350f5b4188558e246985b11626507c2a750ddf2c74c91";
const JOURNAL: &str = "8e0f32257bb1e06295770fd876b99c3bba3626be8999c3554a530fde362e8637";
const NAMES: [&str; 10] = [
    ".",
    "replacement-failed",
    "replacement-checked",
    "replacement-execution",
    "replacement-diagnostic.sock",
    "replacement.sock",
    "replacement.knxprod",
    "replacement-material.json",
    "replacement-selection.json",
    "replacement-host.json",
];
fn observe_names(dir: &Path, now: u64, expected: &str) -> Result<Vec<Original>, Failure> {
    let mut text = String::from("openknx-studio.stopped.v1\n");
    let mut result = Vec::new();
    for (name, kind) in NAMES.into_iter().zip([0, 1, 1, 2, 3, 3, 4, 5, 6, 7]) {
        let path = if name == "." {
            dir.to_path_buf()
        } else {
            dir.join(name)
        };
        let o = Observation::read(
            fs::symlink_metadata(path).map_err(|_| BAD)?,
            kind,
            (geteuid().as_raw(), getegid().as_raw()),
            now,
        )?;
        text.push_str(&o.line(name));
        result.push(Original {
            dev: o.dev,
            ino: o.ino,
            changed: o.changed,
        });
    }
    if hash(text) != expected {
        return Err(BAD);
    }
    Ok(result)
}

fn parse(bytes: &[u8]) -> Result<Value, Failure> {
    unique_json(bytes).map_err(|_| BAD)
}
fn validate_records(
    prior: &[u8],
    spent: &[u8],
    journal: &[u8],
    history: [u8; 32],
    proposal: &str,
    expiry: u64,
) -> Result<(), Failure> {
    let previous = parse(prior)?;
    let receipt = parse(spent)?;
    let a = &receipt["replacement_assertion"];
    let review = &a["replacement"];
    let text = review["proposal"].as_str().ok_or(BAD)?;
    let verified = a["verified_at_utc_seconds"].as_u64().ok_or(BAD)?;
    let expires = a["expires_at_utc_seconds"].as_u64().ok_or(BAD)?;
    let header_end = journal.iter().position(|c| *c == b'\n').ok_or(BAD)?;
    let header = parse(&journal[..header_end])?;
    let tail = journal[header_end + 1..].strip_suffix(b"\n").ok_or(BAD)?;
    if tail.contains(&b'\n') {
        return Err(BAD);
    }
    let end = parse(tail)?;
    let created = header["created_at_utc_seconds"].as_u64().ok_or(BAD)?;
    let until = header["expires_at_utc_seconds"].as_u64().ok_or(BAD)?;
    let stopped = end["observed_at_utc_seconds"].as_u64().ok_or(BAD)?;
    if receipt["schema"] != 2
        || receipt["predecessor_sha256"] != json!(<[u8; 32]>::from(Sha256::digest(prior)))
        || receipt["property_history_sha256"] != json!(history)
        || a["schema"] != 2
        || a["physical_authorization"] != false
        || !a["credential"].is_object()
        || ["issuer", "enrollment_sha256", "credential"]
            .iter()
            .any(|k| a[*k] != previous[*k])
        || a["assertion_sha256"] == previous["assertion_sha256"]
        || verified <= previous["verified_at_utc_seconds"].as_u64().ok_or(BAD)?
        || verified >= expires
        || expires > expiry
        || verified > created
        || created >= until
        || until > expiry
        || stopped < created
        || review["kind"] != "glass_lite_replacement.v2"
        || !text.starts_with("glass_lite_replacement.v2 physical_device id=")
        || hash(text) != proposal
        || a["plan_digest"] != json!(<[u8; 32]>::from(Sha256::digest(text)))
        || header
            != json!({"schema":2,"kind":"device_step_journal.v2","proposal_sha256":proposal,"created_at_utc_seconds":created,"expires_at_utc_seconds":until,"physical_success":false})
        || end
            != json!({"kind":"stopped","index":0,"reason":"download_journal.handoff_refused","observed_at_utc_seconds":stopped})
    {
        return Err(BAD);
    }
    Ok(())
}

pub(crate) struct Request<'a> {
    pub(crate) parent: &'a File,
    pub(crate) directory: &'a Path,
    pub(crate) operator: &'a File,
    pub(crate) files: &'a str,
    pub(crate) original: Time,
    pub(crate) metadata: &'a str,
    pub(crate) diagnostic: &'a str,
    pub(crate) spent: &'a str,
    pub(crate) journal: &'a str,
}
impl Request<'_> {
    pub(crate) fn preserve(
        self,
        mut clock: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut(&[u8], &[u8]) -> Result<identity::Observed, Failure>,
        mut quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        use super::super::super::super::super::execution_directory;
        let parent = self.parent;
        let lock = host_binding::existing_lock(parent).map_err(|_| Failure::Predecessor)?;
        let previous = snapshot(parent, PRIOR).map_err(|_| BAD)?;
        let uid = identity::operator(&previous).map_err(|_| BAD)?;
        let initial = clock()?;
        let names = observe_names(self.directory, initial, self.metadata)?;
        let review =
            source::Set::load(self.operator, uid, self.original.0 as u64, Some(self.files))
                .map_err(source_error)?;
        if initial < review.input.expires_at_utc_seconds {
            return Err(Failure::ReviewActive);
        }
        let pair = Pair::read(
            self.operator,
            uid,
            review,
            (names[0].dev, names[0].ino),
            socket::Stamp {
                dev: names[4].dev,
                ino: names[4].ino,
                changed: self.original,
            },
        )?;
        if pair.digest != self.diagnostic {
            return Err(BAD);
        }
        let review = &pair.review;
        let prior = history(parent, review, initial)?;
        let dir = execution_directory(
            parent,
            &["replacement-assertion.json", "download-steps.jsonl"],
        )
        .map_err(|_| BAD)?;
        let spent = snapshot(&dir, "replacement-assertion.json").map_err(|_| BAD)?;
        let journal = snapshot(&dir, "download-steps.jsonl").map_err(|_| BAD)?;
        if hash(&spent) != self.spent || hash(&journal) != self.journal {
            return Err(BAD);
        }
        validate_records(
            &snapshot(parent, "verified-assertion.json").map_err(|_| BAD)?,
            &spent,
            &journal,
            prior.1,
            &review.proposal,
            review.input.expires_at_utc_seconds,
        )?;
        let [_, _, selection, host] = review.protected();
        let mut last = initial;
        let mut validate = || {
            let now = clock()?;
            if now < last {
                return Err(Failure::Clock);
            }
            last = now;
            host_binding::same_lock(parent, &lock).map_err(|_| BAD)?;
            let seen = observe(host, &previous)?;
            seen.check(
                host,
                &previous,
                Sha256::digest(selection).into(),
                review.input.property_plan_sha256,
                review.input.gateway,
            )
            .map_err(|_| BAD)?;
            if seen.uid != uid
                || snapshot(parent, PRIOR).map_err(|_| BAD)? != previous
                || history(parent, review, now)? != prior
            {
                return Err(Failure::Predecessor);
            }
            pair.check(self.operator)?;
            host_binding::same_lock(parent, &lock).map_err(|_| BAD)?;
            Ok(seen.acl)
        };
        let acl = validate()?;
        quiet()?;
        Attempt {
            parent,
            directory: self.directory,
            acl: &acl,
            execution: names[3],
            socket: names[5],
            files: review.protected(),
        }
        .preserve_stopped(
            [names[1], names[2]],
            names[4],
            [&spent, &journal],
            || observe_names(self.directory, initial, self.metadata).is_ok(),
            || validate().is_ok_and(|x| x == acl),
            || quiet().is_ok(),
        )
    }
}
pub fn run(arguments: Vec<OsString>) -> Result<(), Failure> {
    let [mode, files, time, metadata, image, code] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if mode != "--preserve-stopped-review" || files != FILES || metadata != METADATA {
        return Err(Failure::Arguments);
    }
    let original = original_time(time)?;
    let image = checked_hex(image, 64)?;
    let code = checked_hex(code, 40)?;
    if [FILES, METADATA, SPENT, JOURNAL, DIAGNOSTIC].contains(&image) {
        return Err(Failure::Arguments);
    }
    if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
        return Err(Failure::RootRequired);
    }
    #[cfg(not(test))]
    {
        use super::super::super::{Tool, clock, installed, operator_directory};
        let (parent, id) = installed(Tool::StoppedPreservation, image, code)?;
        let operator = operator_directory()?;
        Request {
            parent: &parent,
            directory: super::super::store_path()?,
            operator: &operator,
            files: FILES,
            original,
            metadata: METADATA,
            diagnostic: DIAGNOSTIC,
            spent: SPENT,
            journal: JOURNAL,
        }
        .preserve(
            || clock().map_err(|_| Failure::Clock),
            |host, previous| {
                if installed(Tool::StoppedPreservation, image, code)?.1 != id {
                    return Err(Failure::Installation);
                }
                identity::installed(host, previous).map_err(|_| Failure::Installation)
            },
            || {
                for path in [
                    "/Library/PrivilegedHelperTools/org.openknxstudio.operator",
                    "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
                ] {
                    crate::service_upgrade::no_open_service_image(path)
                        .map_err(|_| Failure::Conflict)?;
                }
                Ok(())
            },
        )
    }
    #[cfg(test)]
    {
        let _ = (original, code);
        Err(BAD)
    }
}

#[cfg(test)]
pub(crate) fn fixture_records(parent: &File, operator: &File, files: &str, now: u64) -> [u8; 32] {
    let set = source::Set::load(operator, geteuid().as_raw(), now - 1, Some(files)).unwrap();
    history(parent, &set, now).unwrap().1
}
