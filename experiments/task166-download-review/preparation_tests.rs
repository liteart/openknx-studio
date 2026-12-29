// SPDX-License-Identifier: Apache-2.0
// Synthetic predecessor files only. No installed store or device authority.
fn preparation_input() -> (SuccessorFixture, serde_json::Value) {
    preparation_on_route(replacement_scope().gateway, input_bytes())
}

fn preparation_on_route(
    gateway: std::net::SocketAddrV4,
    material: Vec<u8>,
) -> (SuccessorFixture, serde_json::Value) {
    let fixture = SuccessorFixture::on_route(gateway);
    stage_material(&fixture, &material);
    let prior=serde_json::to_vec(&serde_json::json!({"schema":1,"operator_uid":501,"operator_gid":20,"agent_uid":501,
        "operator_acl_uuid":"{00000000-0000-4000-8000-000000000001}","executable_sha256":vec![7;32],
        "executable_cdhash":"b".repeat(40),"plan_digest":fixture.pins.property_plan,"gateway":gateway.to_string()})).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(fixture.directory.path().join("service-manifest.json"))
        .unwrap();
    std::io::Write::write_all(&mut file, &prior).unwrap();
    let before = replacement_start();
    let value = serde_json::json!({"schema":1,"property_plan_sha256":fixture.pins.property_plan,
        "property_file_sha256":<[u8;32]>::from(Sha256::digest(std::fs::read(fixture.directory.path().join("write-plan.json")).unwrap())),
        "spent_assertion_sha256":fixture.pins.assertion,"property_manifest_sha256":<[u8;32]>::from(Sha256::digest(prior)),
        "executable_sha256":vec![8;32],"executable_cdhash":"a".repeat(40),"material_sha256":<[u8;32]>::from(Sha256::digest(material)),
        "gateway":gateway,"expires_at_utc_seconds":150,
        "baseline":{"individual":[1,1,1],"serial":before.target.serial,"mask":before.target.mask,"application":before.target.application,
            "secure_required":false,"load_states":["loaded","loaded","loaded"],
            "spans":before.spans.iter().map(|span|serde_json::json!({"address":span.address,"data":span.data})).collect::<Vec<_>>()}});
    (fixture, value)
}

fn write_preparation(fixture: &SuccessorFixture, value: &serde_json::Value) {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(fixture.directory.path().join("preparation.json"))
        .unwrap();
    std::io::Write::write_all(&mut file, &serde_json::to_vec(value).unwrap()).unwrap();
}

#[test]
fn preparation_outputs_pass_actual_predecessor_material_and_host_readers_once() {
    use super::replacement::successor::RouteLease;
    use super::replacement::successor::preparation::{self, Error};
    let (fixture, value) = preparation_input();
    write_preparation(&fixture, &value);
    preparation::fixture(&fixture.parent, || Ok(100)).unwrap();
    let selected = fixture.directory.path().join("replacement-selection.json");
    let host = fixture.directory.path().join("replacement-host.json");
    use std::os::unix::fs::MetadataExt;
    assert_eq!(selected.metadata().unwrap().mode() & 0o7777, 0o600);
    assert_eq!(host.metadata().unwrap().mode() & 0o7777, 0o600);
    let selected_bytes = std::fs::read(&selected).unwrap();
    let host_bytes = std::fs::read(&host).unwrap();
    let (mut lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        101,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(
        material
            .proposal(&replacement_start(), 101)
            .unwrap()
            .digest(),
        replacement(3).digest()
    );
    assert!(crate::macos_service::replacement_host::fixture(&mut lease, 101, 501, 20).is_ok());
    drop(lease);
    assert_eq!(
        preparation::fixture(&fixture.parent, || Ok(101)),
        Err(Error::ExistingOutput)
    );
    assert_eq!(std::fs::read(selected).unwrap(), selected_bytes);
    assert_eq!(std::fs::read(host).unwrap(), host_bytes);
    fixture.unchanged();
}

#[test]
fn preparation_rejects_incomplete_positional_wrong_target_and_stale_inputs() {
    use super::replacement::successor::preparation;
    for case in 0..12 {
        let (fixture, mut value) = preparation_input();
        match case {
            0 => value["unknown"] = serde_json::json!(true),
            1 => value["baseline"]["load_states"][1] = serde_json::json!("loading"),
            2 => value["baseline"]["spans"][4]["data"] = serde_json::json!([]),
            3 => value["baseline"]["serial"][5] = serde_json::json!(9),
            4 => value["material_sha256"] = serde_json::json!(vec![1; 32]),
            5 => value["expires_at_utc_seconds"] = serde_json::json!(100),
            6 => value["executable_cdhash"] = serde_json::json!("0".repeat(40)),
            7 => value["property_plan_sha256"] = serde_json::json!(vec![0; 32]),
            8 => value["baseline"]["secure_required"] = serde_json::json!(true),
            9 => value["baseline"] = serde_json::json!([]),
            10 => value["baseline"]["spans"][0] = serde_json::json!([16384, [1]]),
            11 => value["baseline"]["spans"]
                .as_array_mut()
                .unwrap()
                .swap(0, 1),
            _ => unreachable!(),
        }
        write_preparation(&fixture, &value);
        assert!(preparation::fixture(&fixture.parent, || Ok(100)).is_err());
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-selection.json")
                .exists()
        );
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-host.json")
                .exists()
        );
        fixture.unchanged();
    }
}

#[test]
fn preparation_rejects_matching_start_and_duplicate_or_positional_material() {
    use super::replacement::successor::preparation;
    for case in ["matching", "duplicate", "material_array"] {
        let (fixture, mut value) = preparation_input();
        if case == "matching" {
            let plan = replacement_plan(3);
            let reviewed = plan.review(plan.digest()).unwrap();
            let spans = value["baseline"]["spans"].as_array_mut().unwrap();
            for span in spans.iter_mut() {
                let count = span["data"].as_array().unwrap().len();
                span["data"] = serde_json::json!(vec![0; count]);
            }
            for step in reviewed.simulation_steps(REPLACEMENT_TARGET).unwrap() {
                if let knx_selected_product_parser::glass_lite_plan::Step::Memory {
                    address,
                    data,
                } = step
                {
                    let span = spans
                        .iter_mut()
                        .find(|span| {
                            let base = span["address"].as_u64().unwrap() as u16;
                            *address >= base
                                && usize::from(*address - base)
                                    < span["data"].as_array().unwrap().len()
                        })
                        .unwrap();
                    let offset = usize::from(*address - span["address"].as_u64().unwrap() as u16);
                    for (index, byte) in data.iter().enumerate() {
                        span["data"][offset + index] = serde_json::json!(byte);
                    }
                }
            }
        } else if case == "material_array" {
            let bytes = b"[]";
            std::fs::write(
                fixture.directory.path().join("replacement-material.json"),
                bytes,
            )
            .unwrap();
            value["material_sha256"] = serde_json::json!(<[u8; 32]>::from(Sha256::digest(bytes)));
        }
        write_preparation(&fixture, &value);
        if case == "duplicate" {
            let path = fixture.directory.path().join("preparation.json");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::write(path, text.replacen('{', "{\"schema\":1,", 1)).unwrap();
        }
        assert!(preparation::fixture(&fixture.parent, || Ok(100)).is_err());
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-selection.json")
                .exists()
        );
    }
}

#[test]
fn preparation_rechecks_changes_permissions_links_and_backwards_time() {
    use super::replacement::successor::preparation::{self, Error};
    for case in [
        "changed",
        "backwards",
        "stale",
        "mode",
        "directory",
        "hardlink",
        "symlink",
        "host_exists",
    ] {
        let (fixture, value) = preparation_input();
        write_preparation(&fixture, &value);
        let path = fixture.directory.path().join("preparation.json");
        match case {
            "mode" => {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap()
            }
            "directory" => std::fs::set_permissions(
                fixture.directory.path(),
                std::fs::Permissions::from_mode(0o750),
            )
            .unwrap(),
            "hardlink" => {
                std::fs::hard_link(&path, fixture.directory.path().join("linked")).unwrap()
            }
            "symlink" => {
                std::fs::rename(&path, fixture.directory.path().join("original.json")).unwrap();
                std::os::unix::fs::symlink("original.json", &path).unwrap();
            }
            "host_exists" => std::fs::write(
                fixture.directory.path().join("replacement-host.json"),
                b"existing",
            )
            .unwrap(),
            _ => {}
        }
        let mut calls = 0;
        let result = preparation::fixture(&fixture.parent, || {
            calls += 1;
            if calls == 2 {
                if case == "changed" {
                    let material = fixture.directory.path().join("replacement-material.json");
                    let mut bytes = std::fs::read(&material).unwrap();
                    bytes.push(b'\n');
                    std::fs::write(material, bytes).unwrap();
                }
                if case == "backwards" {
                    return Ok(99);
                }
                if case == "stale" {
                    return Ok(150);
                }
            }
            Ok(100)
        });
        assert!(result.is_err());
        if case == "backwards" || case == "stale" {
            assert_eq!(result, Err(Error::Expired));
        }
        if case == "host_exists" {
            assert_eq!(
                std::fs::read(fixture.directory.path().join("replacement-host.json")).unwrap(),
                b"existing"
            );
        } else {
            assert!(
                !fixture
                    .directory
                    .path()
                    .join("replacement-host.json")
                    .exists()
            );
        }
        fixture.unchanged();
    }
}

#[test]
fn preparation_entry_rejects_arguments_before_reading_files() {
    use super::replacement::successor::preparation::{Error, run};
    for arguments in [
        vec![],
        vec!["--prepare-review", "--path"],
        vec!["--prepare-review", "extra"],
        vec!["--check-replacement"],
    ] {
        assert_eq!(
            run(arguments
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect()),
            Err(Error::Arguments)
        );
    }
}
