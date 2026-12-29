// SPDX-License-Identifier: Apache-2.0
use super::*;
use std::{fs, io::Write, net::Shutdown, os::unix::fs::PermissionsExt};

fn directory() -> tempfile::TempDir {
    tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/private/tmp")
        .unwrap()
}

fn same_account(stream: &UnixStream) -> bool {
    crate::macos_peer::inspect_peer(stream).is_ok_and(|peer| {
        peer.uid() == geteuid().as_raw() && peer.gid() == nix::unistd::getegid().as_raw()
    })
}

#[test]
fn journal_transfer_arguments_refuse_unknown_modes_and_bad_pins_before_reservation() {
    use std::os::unix::ffi::OsStringExt;
    for args in [
        vec![],
        vec!["--review".into()],
        vec!["--review-and-collect".into()],
        vec!["--review".into(), "a".repeat(64).into()],
        vec!["--review-and-collect".into(), "0".repeat(64).into()],
        vec!["--review-and-collect".into(), "A".repeat(64).into()],
        vec![
            "--review-and-collect".into(),
            OsString::from_vec(vec![0xff]),
        ],
        vec![
            "--review-and-collect".into(),
            "b".repeat(64).into(),
            "other".into(),
        ],
    ] {
        assert_eq!(run(args), Err(Error::Arguments));
    }
}

#[test]
fn journal_transfer_destination_precedes_connect_and_peer_precedes_request() {
    use std::os::unix::net::UnixListener;
    let parent = directory();
    let target = directory();
    let out = target.path().join("download-steps.jsonl");
    fs::write(&out, b"existing").unwrap();
    let path = parent.path().join("replacement.sock");
    let service = UnixListener::bind(&path).unwrap();
    service.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    assert!(
        connect(
            &path,
            target.path(),
            &"a".repeat(64),
            deadline,
            same_account
        )
        .is_err()
    );
    assert_eq!(
        service.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(fs::read(out).unwrap(), b"existing");
    let safe = directory();
    assert!(matches!(
        connect(
            &path,
            safe.path(),
            &"a".repeat(64),
            deadline,
            trusted_service
        ),
        Err(Error::ServiceUnavailable)
    ));
    let (mut peer, _) = service.accept().unwrap();
    peer.set_nonblocking(true).unwrap();
    require_eof(&mut peer, deadline).unwrap();
    assert_eq!(
        fs::metadata(safe.path().join("download-steps.jsonl"))
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn journal_transfer_refuses_truncation_misbinding_peer_change_and_late_delivery() {
    for case in [
        "untrusted",
        "expired",
        "no_eof",
        "truncated",
        "extra",
        "magic",
        "proposal",
        "digest",
        "zero",
        "large",
        "wrong_header",
        "wrong_kind",
        "wrong_terminal",
        "trailing_record",
        "missing_lf",
    ] {
        let dir = directory();
        let proposal = "a".repeat(64);
        let mut first = json!({"schema":2,"kind":"device_step_journal.v2","proposal_sha256":proposal,"physical_success":false});
        let mut last = json!({"kind":"device_rehearsal_terminal.v1","proposal_sha256":proposal,
            "result":"matching_after","physical_success":false,"quarantine":true,"index":53});
        match case {
            "wrong_header" => first["proposal_sha256"] = "b".repeat(64).into(),
            "wrong_terminal" => last["result"] = "failed".into(),
            "wrong_kind" => last["kind"] = "device_writer_terminal.v1".into(),
            _ => {}
        }
        // Only an envelope fixture. None of these cases is a real transcript.
        let mut bytes = format!("{first}\n{}{last}\n", "{}\n".repeat(106)).into_bytes();
        if case == "trailing_record" {
            bytes.extend_from_slice(b"{}\n");
        }
        if case == "missing_lf" {
            bytes.pop();
        }
        let pin = knx_selected_product_parser::sha256(&bytes);
        let size = match case {
            "zero" => 0,
            "large" => MAX_JOURNAL + 1,
            _ => bytes.len(),
        };
        let mut wire = MAGIC.to_vec();
        wire.extend_from_slice(proposal.as_bytes());
        wire.extend_from_slice(pin.as_bytes());
        wire.extend_from_slice(&(size as u32).to_be_bytes());
        wire.extend_from_slice(&bytes);
        match case {
            "magic" => wire[0] ^= 1,
            "proposal" => wire[MAGIC.len()] ^= 1,
            "digest" => wire[MAGIC.len() + 64] ^= 1,
            "truncated" => {
                wire.pop();
            }
            "extra" => wire.push(0),
            _ => {}
        }
        let (stream, mut sender) = UnixStream::pair().unwrap();
        sender
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        sender.write_all(&wire).unwrap();
        if case != "no_eof" {
            sender.shutdown(Shutdown::Write).unwrap();
        }
        let output = Destination::reserve(dir.path()).unwrap();
        let deadline = Instant::now()
            + match case {
                "expired" => Duration::ZERO,
                "no_eof" => Duration::from_millis(40),
                _ => Duration::from_secs(2),
            };
        let receiver = Receiver {
            stream,
            proposal,
            deadline,
            output,
            trusted: if case == "untrusted" {
                trusted_service
            } else {
                same_account
            },
        };
        let error = receiver.collect().unwrap_err();
        match case {
            "expired" | "no_eof" => assert_eq!(error, Error::Timeout),
            "untrusted" => assert_eq!(error, Error::ServiceUnavailable),
            "truncated" => assert_eq!(error, Error::Io),
            _ => assert_eq!(error, Error::InvalidReply, "{case}"),
        }
        assert_eq!(
            fs::metadata(dir.path().join("download-steps.jsonl"))
                .unwrap()
                .len(),
            0
        );
    }
}
