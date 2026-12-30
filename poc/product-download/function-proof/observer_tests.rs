// SPDX-License-Identifier: Apache-2.0
use super::evidence::check_parent;
use super::*;
use nix::unistd::geteuid;
use std::fs::File;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

fn valid() -> Value {
    json!({"schema":1,"gateway":"127.0.0.1:3671","command_group":[1,2,3],"feedback_group":[1,2,4],
        "command_source":[1,2,7],"feedback_source":[1,2,8],"command_dpt":"1.001","feedback_dpt":"1.001",
        "command_secure_required":false,"feedback_secure_required":false,"starting_state":false,
        "route_sha256":"a".repeat(64),"readback_sha256":"b".repeat(64),"expires_at_utc_seconds":160,"window_ms":500})
}
fn parse(b: &[u8]) -> Check<Expected> {
    Input::parse(b, &hash(b))?.expectation()
}

#[test]
fn original_modes_require_one_nonzero_lowercase_pin() {
    let pin = hash(b"test");
    for op in ["--check-observation", "--observe-switches"] {
        assert!(arguments(&[op.into(), pin.clone().into()]).is_ok());
        for wrong in [
            pin.to_uppercase(),
            "0".repeat(64),
            pin[1..].to_string(),
            "".into(),
        ] {
            assert!(arguments(&[op.into(), wrong.into()]).is_err());
        }
        assert!(arguments(&[op.into(), pin.clone().into(), "extra".into()]).is_err());
    }
    for args in [
        vec![],
        vec!["--observe-switches".into()],
        vec!["--send".into(), pin.into()],
    ] {
        assert!(arguments(&args).is_err());
    }
}

#[test]
fn link_requires_two_distinct_pins_and_an_exact_operation() {
    let selection = hash(b"selection");
    let receipt = hash(b"receipt");
    let linked = [
        OsString::from("--check-observation-link"),
        selection.clone().into(),
        receipt.clone().into(),
    ];
    assert!(
        matches!(arguments(&linked), Ok((Action::Link(digest), pin)) if digest == receipt && pin == selection)
    );
    for n in 0..linked.len() {
        assert!(arguments(&linked[..n]).is_err());
    }
    let mut extra = linked.to_vec();
    extra.push("".into());
    assert!(arguments(&extra).is_err());
    for choice in ["--check-observation", "--observe-switches", "--link"] {
        let mut wrong = linked.clone();
        wrong[0] = choice.into();
        assert!(arguments(&wrong).is_err());
    }
    for (index, value) in [
        (1, receipt.clone()),
        (2, selection.clone()),
        (1, "0".repeat(64)),
        (2, "0".repeat(64)),
        (1, selection.to_uppercase()),
        (2, receipt.to_uppercase()),
        (2, receipt[1..].to_owned()),
    ] {
        let mut wrong = linked.clone();
        wrong[index] = value.into();
        assert!(arguments(&wrong).is_err());
    }
}

#[test]
fn incomplete_ambiguous_or_secure_observations_are_denied() {
    let original = valid();
    let bytes = serde_json::to_vec(&original).unwrap();
    assert!(parse(&bytes).is_ok());
    assert!(Input::parse(&bytes, &hash(b"wrong")).is_err());
    let mut duplicate = br#"{"schema":1,"#.to_vec();
    duplicate.extend(&bytes[1..]);
    assert!(parse(&duplicate).is_err());
    assert!(parse(&vec![b' '; MAX_INPUT as usize + 1]).is_err());
    for key in original.as_object().unwrap().keys() {
        let mut v = original.clone();
        v.as_object_mut().unwrap().remove(key);
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    for (key, value) in [
        ("schema", json!(2)),
        ("gateway", json!("224.0.23.12:3671")),
        ("gateway", json!("0.0.0.0:1")),
        ("gateway", json!("127.0.0.1:0")),
        ("gateway", json!("host:3671")),
        ("command_group", json!([1, 2, 4])),
        ("command_group", json!([60, 8, 1])),
        ("feedback_source", json!([1, 2, 7])),
        ("command_source", json!([0, 0, 0])),
        ("command_secure_required", json!(true)),
        ("feedback_secure_required", json!(true)),
        ("command_dpt", json!("1.002")),
        ("feedback_dpt", json!("5.001")),
        ("readback_sha256", json!("a".repeat(64))),
        ("route_sha256", json!("0".repeat(64))),
        ("window_ms", json!(99)),
        ("window_ms", json!(30001)),
        ("credential", json!("denied")),
        ("send", json!(true)),
    ] {
        let mut v = original.clone();
        v[key] = value;
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err(), "{key}");
    }
}

#[test]
fn window_reserves_setup_and_close_with_exclusive_expiration() {
    let bytes = serde_json::to_vec(&valid()).unwrap();
    let mut input = Input::parse(&bytes, &hash(&bytes)).unwrap();
    assert!(input.budget(Duration::from_millis(156499)).is_ok());
    assert!(input.budget(Duration::from_millis(156500)).is_err());
    assert!(input.budget(Duration::from_secs(160)).is_err());
    input.expires_at_utc_seconds = 500;
    assert!(input.budget(Duration::from_secs(199)).is_err());
}

#[test]
fn record_reservation_is_exclusive_and_rejects_replaced_files() {
    let dir = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let parent = File::open(dir.path()).unwrap();
    let mut file = reserve(&parent).unwrap();
    let attempt = record(&parent, &mut file, &[], json!({"kind":"attempt"})).unwrap();
    let path = dir.path().join(REPORT);
    let raw = std::fs::read(&path).unwrap();
    assert!(reserve(&parent).is_err());
    assert!(record(&parent, &mut file, &attempt, json!("x".repeat(MAX_LINE))).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), raw);
    std::fs::rename(&path, dir.path().join("first")).unwrap();
    let _second = reserve(&parent).unwrap();
    assert!(record(&parent, &mut file, &attempt, json!({"kind":"terminal"})).is_err());
    assert!(std::fs::read(path).unwrap().is_empty());
    assert_eq!(std::fs::read(dir.path().join("first")).unwrap(), raw);
}

#[test]
fn bounded_input_is_private_and_single_link() {
    let dir = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let parent = File::open(dir.path()).unwrap();
    let p = dir.path().join(INPUT);
    std::fs::write(&p, b"{}").unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(snapshot(&parent).is_err());
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(snapshot(&parent).unwrap(), b"{}");
    std::fs::write(&p, vec![0; 4097]).unwrap();
    assert!(snapshot(&parent).is_err());
    std::fs::write(&p, b"{}").unwrap();
    let linked = dir.path().join("other");
    std::fs::hard_link(&p, &linked).unwrap();
    assert!(snapshot(&parent).is_err());
    std::fs::remove_file(&p).unwrap();
    std::os::unix::fs::symlink(linked, &p).unwrap();
    assert!(snapshot(&parent).is_err());
}

#[test]
fn changed_intent_cannot_be_completed_even_if_the_length_matches() {
    let dir = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let parent = File::open(dir.path()).unwrap();
    let mut file = reserve(&parent).unwrap();
    let attempt = record(&parent, &mut file, &[], json!({"kind":"attempt"})).unwrap();
    let path = dir.path().join(REPORT);
    let mut altered = attempt.clone();
    altered[9] ^= 1;
    std::fs::write(&path, &altered).unwrap();
    assert!(record(&parent, &mut file, &attempt, json!({"kind":"terminal"})).is_err());
    assert_eq!(std::fs::read(path).unwrap(), altered);
}

#[test]
fn macos_allow_entries_are_refused_on_directory_input_and_receipt() {
    use exacl::{AclEntry, Perm, setfacl};
    use std::os::fd::AsFd;
    let dir = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let parent = File::open(dir.path()).unwrap();
    let path = dir.path().join(INPUT);
    std::fs::write(&path, b"{}").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let input = File::open(path).unwrap();
    let mut report = reserve(&parent).unwrap();
    let deny = |file: &File| {
        let mode = file.metadata().unwrap().mode();
        setfacl(
            file.as_fd(),
            &[AclEntry::allow_user(
                &geteuid().as_raw().to_string(),
                Perm::READ,
                None,
            )],
            None,
        )
        .unwrap();
        assert_eq!(mode, file.metadata().unwrap().mode());
    };
    deny(&input);
    assert!(snapshot(&parent).is_err());
    deny(&report);
    assert!(record(&parent, &mut report, &[], json!({"kind":"attempt"})).is_err());
    assert_eq!(report.metadata().unwrap().len(), 0);
    assert!(check_parent(&parent).is_ok());
    deny(&parent);
    assert!(check_parent(&parent).is_err());
}
