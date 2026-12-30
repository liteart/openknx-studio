// SPDX-License-Identifier: Apache-2.0
//! Synthetic reader results only; no device identity or released evidence.
use super::*;

fn selected() -> Value {
    json!({"schema":4,"gateway":"10.40.7.21:3671","individual":[1,2,7],"group":[1,2,3],
        "serial":[0,131,1,2,3,4],"mask":1797,"application":[0,131,0,144,19],
        "secure_required":false,"writer_retired":true,"exclusive_commissioning_confirmed":true,
        "direct_line_confirmed":true,"plan_sha256":"a".repeat(64),"proposal_sha256":"b".repeat(64),
        "download_receipt_sha256":"c".repeat(64),"before_image_sha256":"d".repeat(64),
        "expires_at_utc_seconds":300})
}

fn records(selection: &Value) -> [Value; 2] {
    let scope = json!({"schema":4,"input_sha256":hash(&serde_json::to_vec(selection).unwrap()),
        "plan_sha256":selection["plan_sha256"],"expires_at_utc_seconds":selection["expires_at_utc_seconds"],
        "purpose":"sectional_after","download_receipt_sha256":selection["download_receipt_sha256"],
        "proposal_sha256":selection["proposal_sha256"],"assertion_sha256":"e".repeat(64),
        "writer_image_sha256":"f".repeat(64),"writer_kind":"device_writer_terminal.v1",
        "locked_before_ns":12_533_000_000u64,"dispatch_reserve_seconds":96,
        "before_image_sha256":selection["before_image_sha256"]});
    let sections: Vec<_> = [
        (16384, 1),
        (16387, 2),
        (16897, 3),
        (17408, 96),
        (17504, 96),
        (17600, 96),
        (17696, 76),
        (17772, 96),
        (17868, 96),
        (17964, 96),
        (18060, 96),
        (18156, 96),
        (18252, 18),
    ]
    .map(|(base, length)| {
        json!({"base":base,"length":length,"actual_length":length,
            "device_close":true,"gateway_close":true,"error":null})
    })
    .into();
    [
        json!({"event":"intent","scope":scope,"started_utc_seconds":100}),
        json!({"event":"terminal","scope":scope,"finished_utc_seconds":150,
            "outcome":"matching_after","sections":sections,"plan_sha256":selection["plan_sha256"],
            "observed_image_sha256":"f".repeat(64),"planned_image_sha256":"f".repeat(64),
            "stable_inputs":true,"cancelled":false,"within_deadline":true,"verified_match":true,
            "physical_success":false,"download_verified":false}),
    ]
}

fn encoded(rows: &[Value]) -> Vec<u8> {
    rows.iter()
        .flat_map(|row| {
            let mut line = serde_json::to_vec(row).unwrap();
            line.push(b'\n');
            line
        })
        .collect()
}

fn observation(released: &str) -> Input {
    let bytes = serde_json::to_vec(&json!({"schema":1,"gateway":"10.40.7.21:3671",
        "command_group":[1,2,3],"feedback_group":[1,2,4],
        "command_source":[1,2,7],"feedback_source":[1,2,8],
        "command_dpt":"1.001","feedback_dpt":"1.001",
        "command_secure_required":false,"feedback_secure_required":false,"starting_state":false,
        "route_sha256":"1".repeat(64),"readback_sha256":released,
        "expires_at_utc_seconds":1060,"window_ms":500}))
    .unwrap();
    Input::parse(&bytes, &hash(&bytes)).unwrap()
}

fn check_rows(selection: &Value, rows: &[Value], now: u64) -> Check<()> {
    let bytes = encoded(rows);
    let released = hash(&bytes);
    validate(
        &serde_json::to_vec(selection).unwrap(),
        &bytes,
        &observation(&released),
        &released,
        Duration::from_secs(now),
    )
}

#[test]
fn complete_historical_reader_keeps_its_own_expired_window() {
    let selection = selected();
    let rows = records(&selection);
    assert_eq!(check_rows(&selection, &rows, 1000), Ok(()));
    assert_eq!(check_rows(&selection, &rows, 150), Ok(()));
    assert!(check_rows(&selection, &rows, 149).is_err());
    // The observation's fresh clock is enforced by the caller, separately.
    assert!(
        observation(&hash(&encoded(&rows)))
            .budget(Duration::from_secs(1000))
            .is_ok()
    );
}

#[test]
fn recorded_clock_bounds_are_exclusive_and_floor_aware() {
    for (start, end, accepted) in [
        (0, 1, false),
        (100, 99, false),
        (100, 300, false),
        (210, 211, false),
        (209, 210, true),
        (1, 299, true),
    ] {
        let selection = selected();
        let mut rows = records(&selection);
        rows[0]["started_utc_seconds"] = json!(start);
        rows[1]["finished_utc_seconds"] = json!(end);
        assert_eq!(check_rows(&selection, &rows, 1000).is_ok(), accepted);
    }
    for (expires, accepted) in [(400, true), (401, false)] {
        let mut selection = selected();
        selection["expires_at_utc_seconds"] = json!(expires);
        assert_eq!(
            check_rows(&selection, &records(&selection), 1000).is_ok(),
            accepted
        );
    }
}

#[test]
fn selection_rejects_missing_duplicate_unknown_or_invalid_fields() {
    let original = selected();
    let input = observation(&"2".repeat(64));
    for key in original.as_object().unwrap().keys() {
        let mut selection = original.clone();
        selection.as_object_mut().unwrap().remove(key);
        assert!(
            ReadbackSelection::parse(&serde_json::to_vec(&selection).unwrap(), &input).is_err()
        );
        selection[key] = Value::Null;
        assert!(
            ReadbackSelection::parse(&serde_json::to_vec(&selection).unwrap(), &input).is_err()
        );
    }
    for (key, value) in [
        ("schema", json!(3)),
        ("schema", json!(4.0)),
        ("gateway", json!("127.0.0.1:3671")),
        ("gateway", json!("10.40.7.21:3672")),
        ("gateway", json!("10.40.7.255:3671")),
        ("individual", json!([1, 2, 0])),
        ("individual", json!([16, 2, 7])),
        ("group", json!([32, 2, 3])),
        ("secure_required", json!(true)),
        ("writer_retired", json!(false)),
        ("exclusive_commissioning_confirmed", json!(false)),
        ("direct_line_confirmed", json!(false)),
        ("mask", json!(1798)),
        ("application", json!([0, 131, 0, 144, 20])),
        ("serial", json!([0, 0, 0, 0, 0, 0])),
        ("serial", json!([255, 255, 255, 255, 255, 255])),
        ("proposal_sha256", original["plan_sha256"].clone()),
        (
            "before_image_sha256",
            original["download_receipt_sha256"].clone(),
        ),
        ("plan_sha256", json!("0".repeat(64))),
        ("proposal_sha256", json!("A".repeat(64))),
        ("extra", json!(false)),
    ] {
        let mut selection = original.clone();
        selection[key] = value;
        assert!(
            check_rows(&selection, &records(&selection), 1000).is_err(),
            "{key}"
        );
    }
    let bytes = serde_json::to_vec(&original).unwrap();
    let duplicate = [br#"{"schema":4,"#.as_slice(), &bytes[1..]].concat();
    assert!(ReadbackSelection::parse(&duplicate, &input).is_err());
}

#[test]
fn repinned_reader_cannot_substitute_command_gateway_source_or_group() {
    for (key, value) in [
        ("gateway", json!("10.40.7.22:3671")),
        ("individual", json!([1, 2, 9])),
        ("group", json!([1, 2, 5])),
    ] {
        let mut selection = selected();
        selection[key] = value;
        assert!(check_rows(&selection, &records(&selection), 1000).is_err());
    }
}

#[test]
fn every_record_field_is_required_and_no_extra_record_or_field_is_accepted() {
    let selection = selected();
    let original = records(&selection);
    for index in 0..2 {
        for key in original[index].as_object().unwrap().keys() {
            let mut rows = original.clone();
            rows[index].as_object_mut().unwrap().remove(key);
            assert!(
                check_rows(&selection, &rows, 1000).is_err(),
                "{index}/{key}"
            );
        }
        let mut rows = original.clone();
        rows[index]["extra"] = json!(false);
        assert!(check_rows(&selection, &rows, 1000).is_err());
        for key in original[index]["scope"].as_object().unwrap().keys() {
            let mut rows = original.clone();
            rows[index]["scope"].as_object_mut().unwrap().remove(key);
            assert!(
                check_rows(&selection, &rows, 1000).is_err(),
                "scope {index}/{key}"
            );
        }
    }
    let mut extra = original.to_vec();
    extra.push(json!({}));
    assert!(check_rows(&selection, &extra, 1000).is_err());
    assert!(check_rows(&selection, &original[..1], 1000).is_err());
}

#[test]
fn repinned_terminal_requires_success_images_and_exact_confirmed_sections() {
    let selection = selected();
    let original = records(&selection);
    for (key, value) in [
        ("outcome", json!("different_after")),
        ("plan_sha256", json!("2".repeat(64))),
        ("observed_image_sha256", json!("2".repeat(64))),
        ("planned_image_sha256", json!("2".repeat(64))),
        ("stable_inputs", json!(false)),
        ("cancelled", json!(true)),
        ("within_deadline", json!(false)),
        ("verified_match", json!(false)),
        ("physical_success", json!(true)),
        ("download_verified", json!(true)),
    ] {
        let mut rows = original.clone();
        rows[1][key] = value;
        assert!(check_rows(&selection, &rows, 1000).is_err(), "{key}");
    }
    for index in 0..13 {
        for (key, value) in [
            ("device_close", json!(false)),
            ("gateway_close", Value::Null),
            ("error", json!("postcheck.cleanup")),
            ("length", json!(1)),
            ("actual_length", json!(0)),
            ("base", json!(0)),
            ("extra", json!(false)),
        ] {
            if key == "length" && index == 0 {
                continue;
            }
            let mut rows = original.clone();
            rows[1]["sections"][index][key] = value;
            assert!(
                check_rows(&selection, &rows, 1000).is_err(),
                "{index}/{key}"
            );
        }
    }
    let mut rows = original;
    rows[1]["sections"].as_array_mut().unwrap().pop();
    assert!(check_rows(&selection, &rows, 1000).is_err());
}

#[test]
fn common_scope_binds_image_kind_input_and_original_writer_timing() {
    let selection = selected();
    for (key, value) in [
        ("schema", json!(3)),
        ("purpose", json!("continuous_before")),
        ("input_sha256", json!("2".repeat(64))),
        ("writer_kind", json!("device_rehearsal_terminal.v1")),
        ("writer_image_sha256", json!("2".repeat(64))),
        ("assertion_sha256", json!("0".repeat(64))),
        ("locked_before_ns", json!(0)),
        ("locked_before_ns", json!(90_000_000_001u64)),
        ("locked_before_ns", json!(16_000_000_000u64)),
        ("dispatch_reserve_seconds", json!(95)),
        ("dispatch_reserve_seconds", json!(97)),
        ("extra", json!(false)),
    ] {
        let mut rows = records(&selection);
        for row in &mut rows {
            row["scope"][key] = value.clone();
        }
        assert!(check_rows(&selection, &rows, 1000).is_err(), "{key}");
    }
    for (ns, reserve) in [(1u64, 96), (13_000_000_001, 99), (15_000_000_000, 102)] {
        let mut rows = records(&selection);
        for row in &mut rows {
            row["scope"]["locked_before_ns"] = json!(ns);
            row["scope"]["dispatch_reserve_seconds"] = json!(reserve);
        }
        assert!(check_rows(&selection, &rows, 1000).is_ok());
    }
}

#[test]
fn canonical_complete_lines_and_both_external_references_are_required() {
    let selection = serde_json::to_vec(&selected()).unwrap();
    let bytes = encoded(&records(&selected()));
    let released = hash(&bytes);
    let input = observation(&released);
    let check = |report: &[u8], reference: &str, input: &Input| {
        validate(
            &selection,
            report,
            input,
            reference,
            Duration::from_secs(1000),
        )
    };
    assert!(check(&bytes, &hash(b"wrong"), &input).is_err());
    assert!(check(&bytes, &released, &observation(&hash(b"wrong"))).is_err());
    for report in [
        bytes[..bytes.len() - 1].to_vec(),
        [bytes.as_slice(), b"\n"].concat(),
        [b" ".as_slice(), bytes.as_slice()].concat(),
        [br#"{"event":"intent","#.as_slice(), &bytes[1..]].concat(),
        vec![b'x'; 2 * MAX_LINE + 1],
    ] {
        let pin = hash(&report);
        assert!(check(&report, &pin, &observation(&pin)).is_err());
    }
}
