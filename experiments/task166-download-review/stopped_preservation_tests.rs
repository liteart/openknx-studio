// SPDX-License-Identifier: Apache-2.0
// Temporary operator and store only. No live assertion is used.
use expired_pair::stopped;
impl ExpiredPairFixture {
    fn stopped_metadata(&self) -> String {
        use std::{fs, os::unix::fs::MetadataExt};
        let sha = knx_selected_product_parser::sha256;
        let mut lines = String::from("openknx-studio.stopped.v1\n");
        for name in [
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
        ] {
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

    fn stopped_trial(&self, change: &str) -> Result<(), PlacementError> {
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
        let ns = self.original.parse::<i64>().unwrap();
        let sha = knx_selected_product_parser::sha256;
        let mut metadata = self.stopped_metadata();
        if change == "metadata" {
            metadata.push('0')
        }
        let request = stopped::Request {
            parent: store,
            directory: &self.store,
            operator: &self.source,
            files: &self.files,
            original: (ns / 1_000_000_000, ns % 1_000_000_000),
            metadata: &metadata,
            diagnostic: &self.diagnostic,
            spent: &sha(&spent),
            journal: &sha(journal.as_bytes()),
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
        assert!(sample.stopped_trial(change).is_err(), "{change}");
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
    sample.stopped_trial("none").unwrap();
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
