// SPDX-License-Identifier: Apache-2.0
// Temporary operator and store only. No live assertion is used.
use expired_pair::stopped;
impl ExpiredPairFixture {
    fn stopped_metadata(&self, incident: stopped::Incident) -> String {
        use std::{fs, os::unix::fs::MetadataExt};
        let sha = knx_selected_product_parser::sha256;
        let mut lines = String::from(match incident {
            stopped::Incident::Refused => "openknx-studio.stopped.v1\n",
            stopped::Incident::Interrupted => "openknx-studio.interrupted.v1\n",
            stopped::Incident::RefusedControl => "openknx-studio.refused-control.v1\n",
            stopped::Incident::RestartUncertain => "openknx-studio.restart-uncertain.v1\n",
            stopped::Incident::RefusedRestart => "openknx-studio.refused-restart.v1\n",
            stopped::Incident::RestartTimeout => "openknx-studio.restart-timeout.v1\n",
        });
        for name in [
            ".",
            "replacement-failed",
            "replacement-checked",
            "replacement-stopped",
            "replacement-interrupted",
            "replacement-refused-control",
            "replacement-unused",
            "replacement-restart-uncertain",
            "replacement-refused-restart",
            "replacement-execution",
            "replacement-diagnostic.sock",
            "replacement.sock",
            "replacement.knxprod",
            "replacement-material.json",
            "replacement-selection.json",
            "replacement-host.json",
        ] {
            if (name == "replacement-stopped" && incident == stopped::Incident::Refused)
                || (name == "replacement-interrupted"
                    && !matches!(
                        incident,
                        stopped::Incident::RefusedControl
                            | stopped::Incident::RestartUncertain
                            | stopped::Incident::RefusedRestart
                            | stopped::Incident::RestartTimeout
                    ))
                || (["replacement-refused-control", "replacement-unused"].contains(&name)
                    && !matches!(
                        incident,
                        stopped::Incident::RestartUncertain
                            | stopped::Incident::RefusedRestart
                            | stopped::Incident::RestartTimeout
                    ))
                || (name == "replacement-restart-uncertain"
                    && !matches!(
                        incident,
                        stopped::Incident::RefusedRestart | stopped::Incident::RestartTimeout
                    ))
                || (name == "replacement-refused-restart"
                    && incident != stopped::Incident::RestartTimeout)
            {
                continue;
            }
            let m = fs::symlink_metadata(if name == "." {
                self.store.as_path().to_path_buf()
            } else {
                self.path(name)
            })
            .unwrap();
            lines.push_str(&format!(
                "{name} {} {} {} {} {} {} {} {} {}\n",
                m.dev(),
                m.ino(),
                m.mode(),
                m.uid(),
                m.gid(),
                m.nlink(),
                m.len(),
                i128::from(m.mtime()) * 1_000_000_000 + i128::from(m.mtime_nsec()),
                i128::from(m.ctime()) * 1_000_000_000 + i128::from(m.ctime_nsec())
            ));
        }
        sha(lines.as_bytes())
    }

    fn stopped_trial(&self, change: &str, interrupted: bool) -> Result<(), PlacementError> {
        self.incident_trial(
            change,
            if interrupted {
                stopped::Incident::Interrupted
            } else {
                stopped::Incident::Refused
            },
        )
    }

    fn incident_trial(
        &self,
        change: &str,
        incident: stopped::Incident,
    ) -> Result<(), PlacementError> {
        use nix::unistd::{fchown, getegid, geteuid};
        use serde_json::{Value, json};
        use std::{
            fs,
            os::unix::{fs::PermissionsExt, net::UnixListener},
        };
        let store = &self.genuine.as_ref().unwrap().sample.old.parent;
        let earlier = self.path("replacement-checked");
        fs::create_dir(&earlier).unwrap();
        fs::set_permissions(&earlier, fs::Permissions::from_mode(0o700)).unwrap();
        fchown(fs::File::open(&earlier).unwrap(), None, Some(getegid())).unwrap();
        if incident != stopped::Incident::Refused {
            let old = self.path("replacement-stopped");
            fs::create_dir(&old).unwrap();
            fs::set_permissions(&old, fs::Permissions::from_mode(0o700)).unwrap();
            fchown(fs::File::open(old).unwrap(), None, Some(getegid())).unwrap();
        }
        if matches!(
            incident,
            stopped::Incident::RefusedControl
                | stopped::Incident::RestartUncertain
                | stopped::Incident::RefusedRestart
                | stopped::Incident::RestartTimeout
        ) {
            let old = self.path("replacement-interrupted");
            fs::create_dir(&old).unwrap();
            fs::set_permissions(&old, fs::Permissions::from_mode(0o700)).unwrap();
            fchown(fs::File::open(old).unwrap(), None, Some(getegid())).unwrap();
        }
        if matches!(
            incident,
            stopped::Incident::RestartUncertain
                | stopped::Incident::RefusedRestart
                | stopped::Incident::RestartTimeout
        ) {
            for name in ["replacement-refused-control", "replacement-unused"] {
                let old = self.path(name);
                fs::create_dir(&old).unwrap();
                fs::set_permissions(&old, fs::Permissions::from_mode(0o700)).unwrap();
                fchown(fs::File::open(old).unwrap(), None, Some(getegid())).unwrap();
            }
        }
        if matches!(
            incident,
            stopped::Incident::RefusedRestart | stopped::Incident::RestartTimeout
        ) {
            let old = self.path("replacement-restart-uncertain");
            fs::create_dir(&old).unwrap();
            fs::set_permissions(&old, fs::Permissions::from_mode(0o700)).unwrap();
            fchown(fs::File::open(old).unwrap(), None, Some(getegid())).unwrap();
        }
        if incident == stopped::Incident::RestartTimeout {
            let old = self.path("replacement-refused-restart");
            fs::create_dir(&old).unwrap();
            fs::set_permissions(&old, fs::Permissions::from_mode(0o700)).unwrap();
            fchown(fs::File::open(old).unwrap(), None, Some(getegid())).unwrap();
        }
        let path = self.path("replacement.sock");
        let listener = UnixListener::bind(&path).unwrap();
        nix::unistd::chown(&path, None, Some(getegid())).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        exacl::setfacl(
            &[&path],
            &[exacl::AclEntry::allow_user(
                &geteuid().to_string(),
                exacl::Perm::WRITE,
                None,
            )],
            Some(exacl::AclOption::SYMLINK_ACL),
        )
        .unwrap();
        drop(listener);
        let previous = fs::read(self.path("verified-assertion.json")).unwrap();
        let mut a: Value = unique_json(&previous).unwrap();
        let html = fs::read_to_string(self.operator.join("replacement-preview.html")).unwrap();
        let text = html
            .split_once("<pre id=\"proposal\"><span>")
            .unwrap()
            .1
            .split_once("</span>")
            .unwrap()
            .0
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&");
        assert_eq!(
            knx_selected_product_parser::sha256(text.as_bytes()),
            self.proposal
        );
        let now = self.expires - 50;
        a["replacement"] = json!({"kind":"glass_lite_replacement.v2","proposal":text});
        a["schema"] = 2.into();
        a["verified_at_utc_seconds"] = now.into();
        a["expires_at_utc_seconds"] = self.expires.into();
        a["plan_digest"] = json!(<[u8; 32]>::from(Sha256::digest(text)));
        a["assertion_sha256"] = json!([27u8; 32].to_vec());
        if change == "counter" {
            a["credential"]["cred"]["counter"] = 7821.into()
        }
        let history = stopped::fixture_records(store, &self.source, &self.files, self.expires);
        let spent=serde_json::to_vec(&json!({"schema":2,"predecessor_sha256":<[u8;32]>::from(Sha256::digest(previous)),"property_history_sha256":history,"replacement_assertion":a})).unwrap();
        let header = json!({"schema":2,"kind":"device_step_journal.v2","proposal_sha256":self.proposal,"created_at_utc_seconds":now,"expires_at_utc_seconds":self.expires,"physical_success":false});
        let end = json!({"kind":"stopped","index":u8::from(change=="index"),"reason":"download_journal.handoff_refused","observed_at_utc_seconds":now});
        let mut journal = format!("{header}\n{end}\n");
        if (incident == stopped::Incident::Interrupted && change != "refused")
            || change == "interrupted"
        {
            journal = interrupted_fixture(header.clone(), now, change);
        }
        if (incident == stopped::Incident::RestartUncertain
            && !matches!(change, "refused" | "interrupted"))
            || change == "restart"
        {
            journal = restart_fixture(header.clone(), now, change);
        }
        if (incident == stopped::Incident::RestartTimeout
            && !matches!(change, "refused" | "interrupted" | "restart"))
            || change == "restart-timeout"
        {
            journal = restart_timeout_fixture(header.clone(), now, change);
        }
        match change {
            "torn-refusal" => {
                journal.pop();
            }
            "reason-refusal" => {
                journal = journal.replace(
                    "download_journal.handoff_refused",
                    "download_journal.invalid_outcome",
                )
            }
            "duplicate-refusal" => {
                journal = journal.replace("\"index\":0", "\"index\":0,\"index\":0")
            }
            "early-refusal" => {
                journal = format!(
                    "{header}\n{}\n",
                    json!({"kind":"stopped","index":0,"reason":"download_journal.handoff_refused","observed_at_utc_seconds":now-1})
                )
            }
            _ => {}
        }
        if change == "extra" {
            journal.push_str("{}\n")
        }
        for (name, bytes) in [
            ("replacement-assertion.json", spent.as_slice()),
            ("download-steps.jsonl", journal.as_bytes()),
        ] {
            let path = self.path("replacement-execution").join(name);
            FailedDiagnosticFixture::write(&path, bytes);
            fchown(fs::File::open(path).unwrap(), None, Some(getegid())).unwrap();
        }
        if change == "lock-missing" {
            fs::rename(
                self.path("enrollment.lock"),
                self.operator.join("retained-lock"),
            )
            .unwrap();
        }
        let ns = self.original.parse::<i64>().unwrap();
        let sha = knx_selected_product_parser::sha256;
        let mut metadata = self.stopped_metadata(incident);
        if change == "metadata" {
            metadata.push('0')
        }
        let mut files = self.files.clone();
        let mut diagnostic = self.diagnostic.clone();
        let mut spent_pin = sha(&spent);
        let mut journal_pin = sha(journal.as_bytes());
        match change {
            "files-pin" => files = "1".repeat(64),
            "diagnostic-pin" => diagnostic = "1".repeat(64),
            "spent-pin" => spent_pin = "1".repeat(64),
            "journal-pin" => journal_pin = "1".repeat(64),
            _ => {}
        }
        let request = stopped::Request {
            incident,
            parent: store,
            directory: &self.store,
            operator: &self.source,
            files: &files,
            original: (ns / 1_000_000_000, ns % 1_000_000_000),
            metadata: &metadata,
            diagnostic: &diagnostic,
            spent: &spent_pin,
            journal: &journal_pin,
        };
        request.preserve(
            || Ok(self.expires - u64::from(change == "active")),
            |_, _| self.checked_facts(),
            || {
                if change == "busy" {
                    Err(PlacementError::Conflict)
                } else {
                    Ok(())
                }
            },
        )
    }
}

#[test]
fn stopped_review_requires_exact_refusal_and_unchanged_credential() {
    for change in ["counter", "index", "extra", "metadata", "active", "busy"] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(sample.stopped_trial(change, false).is_err(), "{change}");
        sample.check_retained();
        for name in [
            "replacement-execution",
            "replacement-diagnostic.sock",
            "replacement.sock",
            "replacement-checked",
        ] {
            assert!(sample.path(name).exists(), "{change}");
        }
        for name in ["replacement-stopped", "replacement-execution.staging"] {
            assert!(!sample.path(name).try_exists().unwrap(), "{change}");
        }
    }
}
#[test]
fn stopped_review_preserves_spent_records_and_both_endpoints() {
    let sample = ExpiredPairFixture::for_preservation();
    sample.stopped_trial("none", false).unwrap();
    for name in [
        "replacement.sock",
        "replacement-diagnostic.sock",
        "replacement-assertion.json",
        "download-steps.jsonl",
    ] {
        assert!(sample.path("replacement-stopped").join(name).exists())
    }
    sample.check_retained();
}

fn interrupted_fixture(header: serde_json::Value, now: u64, change: &str) -> String {
    use serde_json::json;
    let sha = knx_selected_product_parser::sha256;
    let mut journal = format!("{header}\n");
    for index in 0..=15 {
        if index == 10 && change != "missing" {
            journal.push_str(&format!(
                "{}\n",
                json!({"kind":"before_confirmed","at_utc_seconds":now})
            ));
        }
        let intent =
            json!({"kind":"attempted","index":index,"through_index":index,"at_utc_seconds":now});
        let result = json!({"kind":"outcome","index":index,"through_index":index,"at_utc_seconds":now,
            "matches":index<15 || change=="matches","evidence":{"type":"property","length":1,"sha256":sha(&[u8::from(change!="control")])}});
        journal.push_str(&format!("{intent}\n{result}\n"));
    }
    let stop = json!({"kind":"stopped","reason":"download_journal.invalid_outcome","index":15,"observed_at_utc_seconds":now});
    journal.push_str(&format!("{stop}\n"));
    let terminal = json!({"kind":"device_writer_terminal.v1","result":"download_journal.invalid_outcome",
        "proposal_sha256":header["proposal_sha256"],"at_utc_seconds":now,"journal_prefix_sha256":sha(journal.as_bytes()),
        "quarantine":true,"physical_success":false,"functional_effect":"not_tested","index":15,
        "sessions":[{"device_close":true,"gateway_close":change!="open"},{"device_close":null,"gateway_close":null}]});
    format!("{journal}{terminal}\n")
}
#[test]
fn interrupted_review_preserves_the_quarantined_mismatch_separately() {
    let sample = ExpiredPairFixture::for_preservation();
    sample.stopped_trial("none", true).unwrap();
    for name in [
        "replacement.sock",
        "replacement-diagnostic.sock",
        "replacement-assertion.json",
        "download-steps.jsonl",
    ] {
        assert!(sample.path("replacement-interrupted").join(name).exists());
    }
    assert!(sample.path("replacement-stopped").is_dir());
    sample.check_retained();
}
#[test]
fn interrupted_review_rejects_other_journals_and_changed_credentials() {
    for change in [
        "refused", "matches", "control", "open", "missing", "counter", "extra",
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(sample.stopped_trial(change, true).is_err(), "{change}");
        assert!(
            sample
                .path("replacement-execution")
                .join("download-steps.jsonl")
                .exists()
        );
        assert!(!sample.path("replacement-interrupted").try_exists().unwrap());
    }
}

#[test]
fn refused_control_review_preserves_only_the_second_refusal_profile() {
    let sample = ExpiredPairFixture::for_preservation();
    sample
        .incident_trial("none", stopped::Incident::RefusedControl)
        .unwrap();
    for name in [
        "replacement-assertion.json",
        "download-steps.jsonl",
        "replacement.sock",
        "replacement-diagnostic.sock",
    ] {
        assert!(
            sample
                .path("replacement-refused-control")
                .join(name)
                .exists(),
            "{name}"
        );
    }
    for name in [
        "replacement-failed",
        "replacement-checked",
        "replacement-stopped",
        "replacement-interrupted",
    ] {
        assert!(sample.path(name).is_dir(), "{name}");
    }
    sample.check_retained();
}

#[test]
fn refused_control_review_rejects_substitution_and_other_incidents() {
    for change in [
        "counter",
        "index",
        "extra",
        "interrupted",
        "metadata",
        "active",
        "busy",
        "files-pin",
        "diagnostic-pin",
        "spent-pin",
        "journal-pin",
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(
            sample
                .incident_trial(change, stopped::Incident::RefusedControl)
                .is_err(),
            "{change}"
        );
        sample.check_retained();
        assert!(
            sample
                .path("replacement-execution")
                .join("download-steps.jsonl")
                .exists()
        );
        assert!(
            !sample
                .path("replacement-refused-control")
                .try_exists()
                .unwrap()
        );
        assert!(
            !sample
                .path("replacement-execution.staging")
                .try_exists()
                .unwrap()
        );
    }
}
