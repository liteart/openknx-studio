// SPDX-License-Identifier: Apache-2.0
use super::*;
use std::{
    io::Write,
    sync::atomic::{AtomicU8, Ordering},
};

#[test]
fn replacement_connection_client_requires_the_exact_correlated_reply() {
    let correlation = "3".repeat(64);
    let proof = Proof::for_request(&request(&correlation), &[17; 32]).unwrap();
    let reply = proof.reply();
    assert_eq!(
        Proof::matching_reply(&reply, correlation.clone()).unwrap(),
        proof
    );
    assert!(Proof::for_request(&request(&correlation), &[0; 32]).is_none());
    for (field, wrong) in [
        ("schema", json!(2)),
        ("extra", json!(true)),
        ("operation", json!("begin_replacement")),
        ("operation", json!("guarded_execution_report")),
        ("correlation", json!("2".repeat(64))),
        ("proposal_sha256", json!("A".repeat(64))),
        ("proposal_sha256", json!("0".repeat(64))),
        ("proposal_sha256", json!("c".repeat(63))),
        ("proposal_sha256", json!(null)),
    ] {
        let mut changed = reply.clone();
        changed[field] = wrong;
        assert_eq!(
            Proof::matching_reply(&changed, correlation.clone()),
            Err(Error::InvalidReply)
        );
    }
}

#[test]
fn replacement_connection_client_rejects_unknown_peers_extra_bytes_replay_and_silence() {
    for case in [
        "untrusted",
        "changed",
        "extra",
        "duplicate",
        "replay",
        "oversized",
        "missing_eof",
        "truncated",
    ] {
        let (client, mut server) = UnixStream::pair().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let calls = AtomicU8::new(0);
        std::thread::scope(|threads| {
            let call = threads.spawn(|| {
                let limit = if case == "missing_eof" {
                    Instant::now() + Duration::from_millis(250)
                } else {
                    deadline
                };
                exchange(client, limit, |_| {
                    let n = calls.fetch_add(1, Ordering::Relaxed);
                    case != "untrusted" && !(case == "changed" && n == 1)
                })
            });
            server
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            server
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut wire = Vec::new();
            (&mut server).take(1024).read_to_end(&mut wire).unwrap();
            if case == "untrusted" {
                assert!(wire.is_empty());
                assert_eq!(call.join().unwrap(), Err(Error::ServiceUnavailable));
                return;
            }
            let size = u32::from_be_bytes(wire[..4].try_into().unwrap()) as usize;
            assert_eq!(wire.len(), size + 4);
            let cmd = serde_json::from_slice(&wire[4..]).unwrap();
            let mut proof = Proof::for_request(&cmd, &[31; 32]).unwrap();
            if case == "replay" {
                proof.correlation = if proof.correlation.starts_with('1') {
                    "2"
                } else {
                    "1"
                }
                .repeat(64);
            }
            let mut text = proof.reply().to_string();
            if case == "duplicate" {
                text = text.replacen('{', "{\"schema\":1,", 1);
            }
            let length = if case == "oversized" {
                FRAME_LIMIT + 1
            } else {
                text.len()
            };
            let mut bytes = (length as u32).to_be_bytes().to_vec();
            if case != "oversized" {
                bytes.extend_from_slice(text.as_bytes());
            }
            if case == "extra" {
                bytes.push(42);
            }
            if case == "truncated" {
                bytes.pop();
            }
            server.write_all(&bytes).unwrap();
            if case != "missing_eof" {
                server.shutdown(Shutdown::Write).unwrap();
            }
            let error = call.join().unwrap().unwrap_err();
            match case {
                "changed" => assert_eq!(error, Error::ServiceUnavailable),
                "missing_eof" => assert_eq!(error, Error::Timeout),
                "truncated" => assert_eq!(error, Error::Io),
                _ => assert_eq!(error, Error::InvalidReply),
            }
        });
    }
}
