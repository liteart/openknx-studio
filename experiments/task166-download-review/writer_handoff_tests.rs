// SPDX-License-Identifier: Apache-2.0
// Included only by the independent reader's --handoff proof. No installed
// program, approved writer or real transport route is accepted here.
fn run_local_after_reader(
    directory: &std::path::Path,
    mode: &str,
    pin: &str,
) -> (std::process::ExitStatus, String) {
    use std::process::{Command, Stdio};
    assert!(matches!(mode, "--check-readback" | "--readback-after"));
    let reader = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("checked-after-reader");
    let mut child = Command::new(reader)
        .args([mode, pin])
        .current_dir(directory)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(70);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("temporary independent reader exceeded the loopback test window");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut output = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .take(256)
        .read_to_string(&mut output)
        .unwrap();
    assert!(output.len() < 256);
    (status, output)
}

fn transfer_closed_writer(case: &str) {
    use knx_selected_product_parser::sha256;
    use std::{
        fs::{self, OpenOptions},
        io::Write,
        os::unix::fs::OpenOptionsExt,
    };
    exercise_device_dispatch_with(case, |execution, peer, proposal| {
        assert_eq!(*peer.ip(), std::net::Ipv4Addr::LOCALHOST);
        let folder = private_journal_directory();
        let write = |name: &str, bytes: &[u8]| {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(folder.path().join(name))
                .unwrap();
            file.write_all(bytes).unwrap();
            file.sync_all().unwrap();
        };
        let source = execution.join("download-steps.jsonl");
        let journal = fs::read(&source).unwrap();
        assert!(journal.len() <= 64 * 1024);
        let plan = replacement_plan(3);
        let product = fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
        assert_eq!(
            sha256(&product),
            knx_selected_product_parser::GLASS_LITE_REGISTERED_SHA256
        );
        let input = serde_json::to_vec(&serde_json::json!({
            "schema":3, "gateway":peer, "individual":[1,1,1], "group":[1,2,3],
            "serial":REPLACEMENT_TARGET.serial, "mask":REPLACEMENT_TARGET.mask,
            "application":REPLACEMENT_TARGET.application, "secure_required":false,
            "writer_retired":true, "direct_line_confirmed":true, "plan_sha256":plan.digest(),
            "proposal_sha256":proposal, "download_receipt_sha256":sha256(&journal),
            "expires_at_utc_seconds":review_clock() + 240,
        }))
        .unwrap();
        write("replacement.knxprod", &product);
        write("download-steps.jsonl", &journal);
        write("switch-readback.json", &input);
        fs::File::open(folder.path()).unwrap().sync_all().unwrap();

        let pin = sha256(&input);
        let report = folder.path().join("switch-readback.jsonl");
        let run = |mode| run_local_after_reader(folder.path(), mode, &pin);
        let (checked, _) = run("--check-readback");
        assert!(!report.exists());
        let (status, output) = run("--readback-after");
        if case == "complete" {
            assert!(checked.success() && status.success());
            let bytes = fs::read(report).unwrap();
            assert_eq!(output, format!("readback_sha256={}\n", sha256(&bytes)));
            let rows: Vec<serde_json::Value> = bytes
                .split(|byte| *byte == b'\n')
                .filter(|row| !row.is_empty())
                .map(|row| serde_json::from_slice(row).unwrap())
                .collect();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["scope"], rows[1]["scope"]);
            let scope = &rows[0]["scope"];
            assert_eq!(scope["input_sha256"], pin);
            assert_eq!(scope["plan_sha256"], plan.digest());
            assert_eq!(scope["proposal_sha256"], proposal);
            assert_eq!(scope["download_receipt_sha256"], sha256(&journal));
            assert_eq!(
                scope["assertion_sha256"],
                sha256(&fs::read(execution.join("replacement-assertion.json")).unwrap())
            );
            assert_eq!(
                scope["writer_image_sha256"],
                rows[1]["observed_image_sha256"]
            );
            assert_eq!(rows[1]["verified_match"], true);
            assert_eq!(rows[1]["physical_success"], false);
            assert_eq!(rows[1]["download_verified"], false);
            let sections = rows[1]["sections"].as_array().unwrap();
            assert_eq!(sections.len(), 13);
            assert!(
                sections
                    .iter()
                    .all(|row| row["device_close"] == true && row["gateway_close"] == true)
            );
        } else {
            assert_eq!(checked.code(), Some(1));
            assert_eq!(status.code(), Some(1));
            assert!(output.is_empty() && !report.exists());
        }
        assert_eq!(fs::read(source).unwrap(), journal);
    });
}

#[test]
fn protected_writer_handoff_rechecks_the_same_peer_in_an_independent_reader() {
    transfer_closed_writer("complete");
}

#[test]
fn protected_writer_handoff_refuses_filing_loss_and_uncertain_closure() {
    for case in ["filing_expired", "stock"] {
        transfer_closed_writer(case);
    }
}

#[test]
fn protected_writer_handoff_uses_the_copy_received_on_the_original_review_socket() {
    use knx_selected_product_parser::sha256;
    use std::{
        fs::{self, OpenOptions},
        io::Write,
        os::unix::fs::OpenOptionsExt,
    };
    exercise_journal_transfer("complete", |folder, gateway, proposal, released| {
        assert_eq!(*gateway.ip(), std::net::Ipv4Addr::LOCALHOST);
        let product = fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
        assert_eq!(
            sha256(&product),
            knx_selected_product_parser::GLASS_LITE_REGISTERED_SHA256
        );
        let plan = replacement_plan(3);
        let input = serde_json::to_vec(&serde_json::json!({
            "schema":3,"gateway":gateway,"individual":[1,1,1],"group":[1,2,3],
            "serial":REPLACEMENT_TARGET.serial,"mask":REPLACEMENT_TARGET.mask,
            "application":REPLACEMENT_TARGET.application,"secure_required":false,
            "writer_retired":true,"direct_line_confirmed":true,"plan_sha256":plan.digest(),
            "proposal_sha256":proposal,"download_receipt_sha256":released,
            "expires_at_utc_seconds":review_clock()+240,
        }))
        .unwrap();
        for (name, bytes) in [
            ("replacement.knxprod", &product),
            ("switch-readback.json", &input),
        ] {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(folder.join(name))
                .unwrap();
            file.write_all(bytes).unwrap();
            file.sync_all().unwrap();
        }
        fs::File::open(folder).unwrap().sync_all().unwrap();
        let pin = sha256(&input);
        let record = folder.join("switch-readback.jsonl");
        assert!(
            run_local_after_reader(folder, "--check-readback", &pin)
                .0
                .success()
        );
        assert!(!record.exists());
        let (status, output) = run_local_after_reader(folder, "--readback-after", &pin);
        assert!(status.success());
        let bytes = fs::read(record).unwrap();
        assert_eq!(output, format!("readback_sha256={}\n", sha256(&bytes)));
        let rows: Vec<serde_json::Value> = bytes
            .split(|byte| *byte == b'\n')
            .filter(|row| !row.is_empty())
            .map(|row| unique_json(row).unwrap())
            .collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["scope"]["download_receipt_sha256"], released);
        assert_eq!(rows[0]["scope"]["proposal_sha256"], proposal);
        assert_eq!(rows[1]["verified_match"], true);
        assert_eq!(rows[1]["physical_success"], false);
        assert_eq!(rows[1]["sections"].as_array().unwrap().len(), 13);
        assert_eq!(
            sha256(&fs::read(folder.join("download-steps.jsonl")).unwrap()),
            released
        );
    });
}
