// SPDX-License-Identifier: Apache-2.0
//! Disjoint, pinned expired reviews. No grant loader.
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

#[path = "interrupted.rs"]
mod interrupted;
#[path = "refused_control.rs"]
mod refused_control;
#[path = "refused_restart.rs"]
mod refused_restart;
#[path = "restart_timeout.rs"]
mod restart_timeout;
#[path = "restart_uncertain.rs"]
mod restart_uncertain;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Incident {
    Refused,
    Interrupted,
    RefusedControl,
    RestartUncertain,
    RefusedRestart,
    RestartTimeout,
}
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
fn observe_names(
    dir: &Path,
    now: u64,
    expected: &str,
    incident: Incident,
) -> Result<Vec<Original>, Failure> {
    let mut text = String::from(match incident {
        Incident::Refused => "openknx-studio.stopped.v1\n",
        Incident::Interrupted => "openknx-studio.interrupted.v1\n",
        Incident::RefusedControl => "openknx-studio.refused-control.v1\n",
        Incident::RestartUncertain => "openknx-studio.restart-uncertain.v1\n",
        Incident::RefusedRestart => "openknx-studio.refused-restart.v1\n",
        Incident::RestartTimeout => "openknx-studio.restart-timeout.v1\n",
    });
    let mut result = Vec::new();
    let mut entries: Vec<_> = NAMES
        .into_iter()
        .zip([0, 1, 1, 2, 3, 3, 4, 5, 6, 7])
        .collect();
    if incident != Incident::Refused {
        entries.insert(3, ("replacement-stopped", 1));
    }
    if matches!(
        incident,
        Incident::RefusedControl
            | Incident::RestartUncertain
            | Incident::RefusedRestart
            | Incident::RestartTimeout
    ) {
        entries.insert(4, ("replacement-interrupted", 1));
    }
    if matches!(
        incident,
        Incident::RestartUncertain | Incident::RefusedRestart | Incident::RestartTimeout
    ) {
        entries.insert(5, ("replacement-refused-control", 1));
        entries.insert(6, ("replacement-unused", 1));
    }
    if matches!(
        incident,
        Incident::RefusedRestart | Incident::RestartTimeout
    ) {
        entries.insert(7, ("replacement-restart-uncertain", 1));
    }
    if incident == Incident::RestartTimeout {
        entries.insert(8, ("replacement-refused-restart", 1));
    }
    for (name, kind) in entries {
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
    incident: Incident,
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
    let created = header["created_at_utc_seconds"].as_u64().ok_or(BAD)?;
    let until = header["expires_at_utc_seconds"].as_u64().ok_or(BAD)?;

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
        || review["kind"] != "glass_lite_replacement.v2"
        || !text.starts_with("glass_lite_replacement.v2 physical_device id=")
        || hash(text) != proposal
        || a["plan_digest"] != json!(<[u8; 32]>::from(Sha256::digest(text)))
        || header
            != json!({"schema":2,"kind":"device_step_journal.v2","proposal_sha256":proposal,"created_at_utc_seconds":created,"expires_at_utc_seconds":until,"physical_success":false})
    {
        return Err(BAD);
    }
    match incident {
        Incident::Interrupted => interrupted::classify(journal, proposal, created, until),
        Incident::RestartUncertain => {
            restart_uncertain::classify(journal, proposal, created, until)
        }
        Incident::RestartTimeout => restart_timeout::classify(journal, proposal, created, until),
        Incident::Refused | Incident::RefusedControl | Incident::RefusedRestart => {
            let tail = journal[header_end + 1..].strip_suffix(b"\n").ok_or(BAD)?;
            if tail.contains(&b'\n') {
                return Err(BAD);
            }
            let end = parse(tail)?;
            let stopped = end["observed_at_utc_seconds"].as_u64().ok_or(BAD)?;
            if stopped < created
                || end
                    != json!({"kind":"stopped","index":0,"reason":"download_journal.handoff_refused","observed_at_utc_seconds":stopped})
            {
                return Err(BAD);
            }
            Ok(())
        }
    }
}

pub(crate) struct Request<'a> {
    pub(crate) incident: Incident,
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
        let names = observe_names(self.directory, initial, self.metadata, self.incident)?;
        let execution = match self.incident {
            Incident::Refused => 3,
            Incident::Interrupted => 4,
            Incident::RefusedControl => 5,
            Incident::RestartUncertain => 7,
            Incident::RefusedRestart => 8,
            Incident::RestartTimeout => 9,
        };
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
                dev: names[execution + 1].dev,
                ino: names[execution + 1].ino,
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
            self.incident,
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
        let attempt = Attempt {
            parent,
            directory: self.directory,
            acl: &acl,
            execution: names[execution],
            socket: names[execution + 2],
            files: review.protected(),
        };
        let initial_check =
            || observe_names(self.directory, initial, self.metadata, self.incident).is_ok();
        let recheck = || validate().is_ok_and(|x| x == acl);
        let confirm = || quiet().is_ok();
        let diagnostic = names[execution + 1];
        let records = [spent.as_slice(), journal.as_slice()];
        match self.incident {
            Incident::Refused => attempt.preserve_stopped(
                [names[1], names[2]],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
            Incident::RestartTimeout => attempt.preserve_restart_timeout(
                [
                    names[1], names[2], names[3], names[4], names[5], names[6], names[7], names[8],
                ],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
            Incident::RefusedRestart => attempt.preserve_refused_restart(
                [
                    names[1], names[2], names[3], names[4], names[5], names[6], names[7],
                ],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
            Incident::RestartUncertain => attempt.preserve_restart_uncertain(
                [names[1], names[2], names[3], names[4], names[5], names[6]],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
            Incident::RefusedControl => attempt.preserve_refused_control(
                [names[1], names[2], names[3], names[4]],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
            Incident::Interrupted => attempt.preserve_interrupted(
                [names[1], names[2], names[3]],
                diagnostic,
                records,
                initial_check,
                recheck,
                confirm,
            ),
        }
    }
}
pub fn run(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::Refused)
}
pub fn run_interrupted(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::Interrupted)
}
pub fn run_refused_control(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::RefusedControl)
}
pub fn run_restart_uncertain(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::RestartUncertain)
}
pub fn run_refused_restart(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::RefusedRestart)
}
pub fn run_restart_timeout(arguments: Vec<OsString>) -> Result<(), Failure> {
    run_pinned(arguments, Incident::RestartTimeout)
}
fn run_pinned(arguments: Vec<OsString>, incident: Incident) -> Result<(), Failure> {
    let (flag, inputs, meta, receipt, journal_pin, diagnostic) = match incident {
        Incident::RestartTimeout => (
            "--preserve-restart-timeout-review",
            restart_timeout::FILES,
            restart_timeout::METADATA,
            restart_timeout::SPENT,
            restart_timeout::JOURNAL,
            restart_timeout::DIAGNOSTIC,
        ),
        Incident::RefusedRestart => (
            "--preserve-refused-restart-review",
            refused_restart::FILES,
            refused_restart::METADATA,
            refused_restart::SPENT,
            refused_restart::JOURNAL,
            refused_restart::DIAGNOSTIC,
        ),
        Incident::RestartUncertain => (
            "--preserve-restart-uncertain-review",
            restart_uncertain::FILES,
            restart_uncertain::METADATA,
            restart_uncertain::SPENT,
            restart_uncertain::JOURNAL,
            restart_uncertain::DIAGNOSTIC,
        ),
        Incident::RefusedControl => (
            "--preserve-refused-control-review",
            refused_control::FILES,
            refused_control::METADATA,
            refused_control::SPENT,
            refused_control::JOURNAL,
            refused_control::DIAGNOSTIC,
        ),
        Incident::Refused => (
            "--preserve-stopped-review",
            FILES,
            METADATA,
            SPENT,
            JOURNAL,
            DIAGNOSTIC,
        ),
        Incident::Interrupted => (
            "--preserve-interrupted-review",
            interrupted::FILES,
            interrupted::METADATA,
            interrupted::SPENT,
            interrupted::JOURNAL,
            interrupted::DIAGNOSTIC,
        ),
    };
    let [mode, files, time, metadata, image, code] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if mode != flag || files != inputs || metadata != meta {
        return Err(Failure::Arguments);
    }
    let original = original_time(time)?;
    let image = checked_hex(image, 64)?;
    let code = checked_hex(code, 40)?;
    if [inputs, meta, receipt, journal_pin, diagnostic].contains(&image) {
        return Err(Failure::Arguments);
    }
    if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
        return Err(Failure::RootRequired);
    }
    #[cfg(not(test))]
    {
        use super::super::super::{Tool, clock, installed, operator_directory};
        let tool = || match incident {
            Incident::Refused => Tool::StoppedPreservation,
            Incident::Interrupted => Tool::InterruptedPreservation,
            Incident::RefusedControl => Tool::RefusedControlPreservation,
            Incident::RestartUncertain => Tool::RestartUncertainPreservation,
            Incident::RefusedRestart => Tool::RefusedRestartPreservation,
            Incident::RestartTimeout => Tool::RestartTimeoutPreservation,
        };
        let (parent, id) = installed(tool(), image, code)?;
        let operator = operator_directory()?;
        Request {
            parent: &parent,
            directory: super::super::store_path()?,
            operator: &operator,
            incident,
            files: inputs,
            original,
            metadata: meta,
            diagnostic,
            spent: receipt,
            journal: journal_pin,
        }
        .preserve(
            || clock().map_err(|_| Failure::Clock),
            |host, previous| {
                if installed(tool(), image, code)?.1 != id {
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
