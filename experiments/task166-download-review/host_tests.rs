// SPDX-License-Identifier: Apache-2.0
// Temporary host records and synthetic account facts only.
fn stage_test_host(
    fixture: &SuccessorFixture,
    gateway: std::net::SocketAddrV4,
    uid: u32,
    gid: u32,
) {
    let selection =
        std::fs::read(fixture.directory.path().join("replacement-selection.json")).unwrap();
    let prior = serde_json::to_vec(&serde_json::json!({
        "schema":1, "operator_uid":uid,"operator_gid":gid,"agent_uid":uid,
        "operator_acl_uuid":"{00000000-0000-4000-8000-000000000001}",
        "executable_sha256":vec![7;32],"executable_cdhash":"b".repeat(40),
        "plan_digest":fixture.pins.property_plan,"gateway":gateway.to_string()
    }))
    .unwrap();
    let host = serde_json::to_vec(&serde_json::json!({
        "schema":1,"executable_sha256":vec![8;32],"executable_cdhash":"a".repeat(40),
        "property_manifest_sha256":<[u8;32]>::from(Sha256::digest(&prior)),
        "selection_sha256":<[u8;32]>::from(Sha256::digest(&selection))
    }))
    .unwrap();
    for (name, bytes) in [
        ("service-manifest.json", prior),
        ("replacement-host.json", host),
    ] {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(fixture.directory.path().join(name))
            .unwrap();
        std::io::Write::write_all(&mut file, &bytes).unwrap();
    }
}

#[test]
fn replacement_host_check_rejects_arguments_and_unprivileged_entry() {
    use crate::macos_service::{Error as HostError, replacement_host::run};
    for extra in [
        "--operator-service-only",
        "--approve",
        "--help",
        "--review",
        "--path",
    ] {
        assert_eq!(run(vec![extra.into()]), Err(HostError::Arguments));
        assert_eq!(
            run(vec!["--check-replacement".into(), extra.into()]),
            Err(HostError::Arguments)
        );
    }
    assert_eq!(run(vec![]), Err(HostError::Arguments));
    assert_eq!(
        run(vec!["--check-replacement".into()]),
        Err(HostError::RootRequired)
    );
}

#[test]
fn replacement_host_requires_exact_service_identity_and_historical_manifest() {
    use super::replacement::successor::RouteLease;
    use crate::macos_service::replacement_host;
    let (fixture, _) = prepared_input_fixture();
    let dir = fixture.directory.path();
    let check = |uid, gid| {
        let mut lease = RouteLease::selected_fixture(&fixture.parent, 100)?;
        let result = replacement_host::fixture(&mut lease, 100, uid, gid);
        assert_eq!(lease.check_bound_host(100).is_ok(), result.is_ok());
        result.map_err(|_| super::Error::PlanMismatch)
    };
    assert!(check(501, 20).is_err());
    stage_test_host(&fixture, replacement_scope().gateway, 501, 20);
    assert!(check(502, 20).is_err());
    assert!(check(501, 21).is_err());
    assert_eq!(check(501, 20).unwrap().uid(), 501);
    let host_path = dir.join("replacement-host.json");
    let prior_path = dir.join("service-manifest.json");
    let valid = std::fs::read(&host_path).unwrap();
    let prior = std::fs::read(&prior_path).unwrap();
    let write = |path: &std::path::Path, value: &serde_json::Value| {
        std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap()
    };
    for (key, change) in [
        ("schema", serde_json::json!(2)),
        ("grant", serde_json::json!(true)),
        ("executable_sha256", serde_json::json!(vec![9; 32])),
        ("executable_cdhash", serde_json::json!("c".repeat(40))),
        ("selection_sha256", serde_json::json!(vec![0; 32])),
        ("property_manifest_sha256", serde_json::json!(vec![9; 32])),
    ] {
        let mut host: serde_json::Value = unique_json(&valid).unwrap();
        host[key] = change;
        write(&host_path, &host);
        assert!(check(501, 20).is_err(), "{key}");
    }
    std::fs::write(
        &host_path,
        String::from_utf8(valid.clone())
            .unwrap()
            .replacen('{', "{\"schema\":1,", 1),
    )
    .unwrap();
    assert!(check(501, 20).is_err());
    for (key, change) in [
        (
            "operator_acl_uuid",
            serde_json::json!("{00000000-0000-4000-8000-000000000002}"),
        ),
        ("gateway", serde_json::json!("192.0.2.77:3671")),
        ("plan_digest", serde_json::json!(vec![9; 32])),
        ("executable_sha256", serde_json::json!(vec![9; 32])),
        ("agent_uid", serde_json::json!(502)),
        ("operator_uid", serde_json::json!(0)),
    ] {
        let mut manifest: serde_json::Value = unique_json(&prior).unwrap();
        manifest[key] = change;
        let bytes = serde_json::to_vec(&manifest).unwrap();
        let mut host: serde_json::Value = unique_json(&valid).unwrap();
        host["property_manifest_sha256"] =
            serde_json::json!(<[u8; 32]>::from(Sha256::digest(&bytes)));
        write(&host_path, &host);
        std::fs::write(&prior_path, bytes).unwrap();
        assert!(check(501, 20).is_err(), "{key}");
    }
    fixture.unchanged();
}

#[test]
fn replacement_host_rechecks_lock_and_both_manifests_before_sampling() {
    use super::replacement::successor::RouteLease;
    use crate::macos_service::replacement_host;
    for name in [
        "service-manifest.json",
        "replacement-host.json",
        "enrollment.lock",
    ] {
        let (fixture, _) = prepared_input_fixture();
        stage_test_host(&fixture, replacement_scope().gateway, 501, 20);
        let acquire = || RouteLease::selected_fixture(&fixture.parent, 100);
        let mut lease = acquire().unwrap();
        assert!(lease.check_store(&fixture.parent).is_ok());
        let other = private_journal_directory();
        assert!(
            lease
                .check_store(&std::fs::File::open(other.path()).unwrap())
                .is_err()
        );
        replacement_host::fixture(&mut lease, 101, 501, 20).unwrap();
        assert!(replacement_host::fixture(&mut lease, 101, 501, 20).is_err());
        let path = fixture.directory.path().join(name);
        if name == "enrollment.lock" {
            std::fs::remove_file(&path).unwrap();
            assert!(acquire().is_err());
            assert!(!path.exists());
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
                .unwrap();
        } else {
            let mut same = std::fs::read(&path).unwrap();
            same.push(b' ');
            std::fs::write(path, same).unwrap();
        }
        assert!(lease.reserve_sample(102, 150).is_err());
        assert_eq!(
            std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        fixture.unchanged();
    }
}
