// SPDX-License-Identifier: Apache-2.0
// Offline private preview fixtures only. No service or operator ceremony.

fn prepared_preview_fixture(material: Vec<u8>) -> SuccessorFixture {
    use super::replacement::successor::preparation;
    let (fixture, input) = preparation_on_route("10.19.1.9:3671".parse().unwrap(), material);
    write_preparation(&fixture, &input);
    preparation::fixture(&fixture.parent, || Ok(100)).unwrap();
    fixture
}

fn preview_sources(fixture: &SuccessorFixture) -> Vec<Option<Vec<u8>>> {
    [
        "preparation.json",
        "replacement-material.json",
        "replacement.knxprod",
        "replacement-selection.json",
        "replacement-host.json",
    ]
    .map(|name| std::fs::read(fixture.directory.path().join(name)).ok())
    .into()
}

fn preview_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[test]
fn preview_matches_exact_device_proposal_and_escaped_review_without_overwriting() {
    use super::replacement::successor::{
        RouteLease,
        preparation::{self, Error},
    };
    use std::os::unix::fs::MetadataExt;
    let effects = "\n<!--value--> Literal & <script>alert(\"fixture\")</script> > ' quoted\n";
    let recovery = "Manual & <button onclick='fixture()'>recovery</button> > \"quoted\"\n";
    let mut input: serde_json::Value = unique_json(&device_material()).unwrap();
    input["effects"] = effects.into();
    input["recovery"] = recovery.into();
    let fixture = prepared_preview_fixture(serde_json::to_vec(&input).unwrap());
    let sources = preview_sources(&fixture);
    // Rebuild independently through the protected material reader, without
    // obtaining a challenge or using any output from the preview renderer.
    let (lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        101,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let reviewed = material.reviewed().unwrap();
    let proposal = material.proposal(&replacement_start(), 101).unwrap();
    assert!(proposal.is_device_replacement());
    assert_eq!(
        proposal
            .device_steps(&reviewed, material.scope(), &replacement_start(), 101)
            .unwrap()
            .len(),
        54
    );
    let review = material.review(&proposal).unwrap();
    assert_eq!(review.effects(), effects);
    assert_eq!(review.recovery(), recovery);
    drop(lease);
    let returned = preparation::preview_fixture(&fixture.parent, || Ok(101)).unwrap();
    let path = fixture.directory.path().join("replacement-preview.html");
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(returned, knx_selected_product_parser::sha256(&bytes));
    assert_eq!(returned.len(), 64);
    assert!(
        returned
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    let metadata = std::fs::symlink_metadata(&path).unwrap();
    assert!(metadata.is_file());
    assert_eq!(metadata.uid(), nix::unistd::geteuid().as_raw());
    assert_eq!(metadata.mode() & 0o7777, 0o600);
    assert_eq!(metadata.nlink(), 1);
    let html = std::str::from_utf8(&bytes).unwrap();
    for (id, literal) in [
        ("proposal", proposal.private_record()),
        ("digest", proposal.digest()),
        ("effects", effects),
        ("recovery", recovery),
        ("expires", "150"),
    ] {
        let field = format!(
            "<pre id=\"{id}\"><span>{}</span></pre>",
            preview_text(literal)
        );
        assert_eq!(html.matches(&field).count(), 1, "{id}");
    }
    let steps: Vec<_> = proposal
        .private_record()
        .lines()
        .filter(|line| {
            line.as_bytes().get(..3).is_some_and(|prefix| {
                prefix[..2].iter().all(u8::is_ascii_digit) && prefix[2] == b' '
            })
        })
        .collect();
    assert_eq!(steps.len(), 54);
    for (index, step) in steps.iter().enumerate() {
        assert!(step.starts_with(&format!("{index:02} ")));
    }
    assert!(html.contains("03 authorize_once external_input required_level=0"));
    for tag in ["<script", "<iframe", "<form", "<input", "<button"] {
        assert!(!html.to_ascii_lowercase().contains(tag));
    }
    assert_eq!(
        preparation::preview_fixture(&fixture.parent, || Ok(102)),
        Err(Error::ExistingOutput)
    );
    let after = std::fs::symlink_metadata(&path).unwrap();
    assert_eq!((metadata.dev(), metadata.ino()), (after.dev(), after.ino()));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(preview_sources(&fixture), sources);
    assert_eq!(
        std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    fixture.unchanged();
}

#[test]
fn preview_refuses_stale_unprepared_changed_or_unsafe_sources() {
    use super::replacement::successor::preparation;
    for case in [
        "stale",
        "missing_host",
        "missing_selection",
        "changed_host",
        "changed_selection",
        "changed_material",
        "rehearsal",
        "mode",
        "directory",
        "hardlink",
        "symlink",
        "preview_symlink",
    ] {
        let fixture = if case == "rehearsal" {
            let (fixture, value) = preparation_input();
            write_preparation(&fixture, &value);
            preparation::fixture(&fixture.parent, || Ok(100)).unwrap();
            fixture
        } else {
            prepared_preview_fixture(device_material())
        };
        let root = fixture.directory.path();
        let preview = root.join("replacement-preview.html");
        let name = match case {
            "missing_host" | "changed_host" => "replacement-host.json",
            "changed_material" => "replacement-material.json",
            _ => "replacement-selection.json",
        };
        let path = root.join(name);
        match case {
            "missing_host" | "missing_selection" => std::fs::remove_file(&path).unwrap(),
            "changed_host" | "changed_selection" | "changed_material" => {
                let mut bytes = std::fs::read(&path).unwrap();
                bytes.push(b'\n');
                std::fs::write(&path, bytes).unwrap();
            }
            "mode" => {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap()
            }
            "directory" => {
                std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o750)).unwrap()
            }
            "hardlink" => std::fs::hard_link(&path, root.join("linked")).unwrap(),
            "symlink" => {
                std::fs::rename(&path, root.join("original.json")).unwrap();
                std::os::unix::fs::symlink("original.json", &path).unwrap();
            }
            "preview_symlink" => {
                std::fs::write(root.join("retained.html"), b"retained").unwrap();
                std::os::unix::fs::symlink("retained.html", &preview).unwrap();
            }
            _ => {}
        }
        let sources = preview_sources(&fixture);
        assert!(
            preparation::preview_fixture(&fixture.parent, || Ok(if case == "stale" {
                150
            } else {
                101
            }))
            .is_err(),
            "{case}"
        );
        assert_eq!(preview_sources(&fixture), sources, "{case}");
        if case == "preview_symlink" {
            assert!(std::fs::symlink_metadata(&preview).unwrap().is_symlink());
            assert_eq!(
                std::fs::read(root.join("retained.html")).unwrap(),
                b"retained"
            );
        } else {
            assert!(!preview.exists(), "{case}");
        }
        fixture.unchanged();
    }
}

#[test]
fn preview_rechecks_source_changes_and_refuses_clock_regression() {
    use super::replacement::successor::preparation::{self, Error};
    for case in ["backwards", "expires", "changed"] {
        let fixture = prepared_preview_fixture(device_material());
        let mut calls = 0;
        let result = preparation::preview_fixture(&fixture.parent, || {
            calls += 1;
            if calls >= 2 {
                if case == "backwards" {
                    return Ok(100);
                }
                if case == "expires" {
                    return Ok(150);
                }
                if calls == 2 {
                    let path = fixture.directory.path().join("replacement-material.json");
                    let mut bytes = std::fs::read(&path).unwrap();
                    bytes.push(b'\n');
                    std::fs::write(path, bytes).unwrap();
                }
            }
            Ok(101)
        });
        assert!(calls >= 2);
        if case == "changed" {
            assert!(result.is_err());
            assert!(
                !fixture
                    .directory
                    .path()
                    .join("replacement-preview.html")
                    .exists()
            );
        } else {
            assert_eq!(result, Err(Error::Expired));
        }
        assert_eq!(
            std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        fixture.unchanged();
    }
}

#[test]
fn preview_never_releases_a_digest_after_filing_loss() {
    use super::replacement::successor::preparation;
    for (when, name) in [
        (3, "replacement-selection.json"),
        (3, "replacement-host.json"),
        (4, "replacement-preview.html"),
        (4, "replacement-material.json"),
    ] {
        let fixture = prepared_preview_fixture(device_material());
        let mut calls = 0;
        let path = fixture.directory.path().join(name);
        let result = preparation::preview_fixture(&fixture.parent, || {
            calls += 1;
            if calls == when {
                let mut bytes = std::fs::read(&path).unwrap();
                bytes.push(b'\n');
                std::fs::write(&path, bytes).unwrap();
            }
            Ok(101)
        });
        assert_eq!(calls, when);
        assert!(result.is_err(), "{name}");
        // Never recover or overwrite a possibly published document.
        assert_eq!(
            preparation::preview_fixture(&fixture.parent, || Ok(102)),
            Err(preparation::Error::ExistingOutput)
        );
    }
}
