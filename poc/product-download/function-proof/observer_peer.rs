// SPDX-License-Identifier: Apache-2.0
//! Actual observer command against a fresh, owned loopback peer only.
//! No installed gateway, input archive, physical press or load is involved.
use super::{CHANNEL, Close, ack, close, handshake, send};
use knust::protocol::{
    Address, CemiFrame, DptValue, GroupAddress, GroupValueService, IndividualAddress, MessageCode,
    Switch,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::UdpSocket,
    time::{sleep, timeout},
};

const CASE_LIMIT: Duration = Duration::from_secs(12);
const RECORD_LIMIT: usize = 65_536;
const INPUT: &str = "switch-observation.json";
const RECORD: &str = "switch-observation.jsonl";

struct OwnedChild(Child);

impl OwnedChild {
    async fn exit(&mut self) -> ExitStatus {
        let deadline = Instant::now() + CASE_LIMIT;
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < deadline, "owned observer child timed out");
            sleep(Duration::from_millis(5)).await;
        }
    }

    fn interrupt(&mut self) {
        assert!(
            self.0.try_wait().unwrap().is_none(),
            "observer exited before test interruption"
        );
        // Only this guard's own unreaped child can receive the test signal.
        let pid = i32::try_from(self.0.id()).unwrap();
        nix::sys::signal::kill(
            nix::unistd::Pid::from_raw(pid),
            nix::sys::signal::Signal::SIGINT,
        )
        .unwrap();
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if self.0.try_wait().is_ok_and(|status| status.is_some()) {
            return;
        }
        let _ = self.0.kill();
        // Bound cleanup even when another assertion or the peer watchdog fails.
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if self.0.try_wait().is_ok_and(|status| status.is_some()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Observation {
    directory: tempfile::TempDir,
    digest: String,
}

impl Observation {
    fn new(gateway: std::net::SocketAddr) -> Self {
        assert!(gateway.ip().is_loopback());
        let directory = tempfile::Builder::new()
            .prefix("task179-observer-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        assert_eq!(directory.path().metadata().unwrap().mode() & 0o7777, 0o700);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let input = json!({
            "schema":1, "gateway":gateway.to_string(),
            "command_group":[1,2,3], "feedback_group":[1,2,4],
            "command_source":[1,2,7], "feedback_source":[1,2,8],
            "command_dpt":"1.001", "feedback_dpt":"1.001",
            "command_secure_required":false, "feedback_secure_required":false,
            "starting_state":false, "route_sha256":"a".repeat(64), "readback_sha256":"b".repeat(64),
            "expires_at_utc_seconds":now+60, "window_ms":500,
        });
        let bytes = serde_json::to_vec(&input).unwrap();
        use std::fmt::Write as _;
        let mut digest = String::new();
        for byte in Sha256::digest(&bytes) {
            write!(digest, "{byte:02x}").unwrap();
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(directory.path().join(INPUT))
            .unwrap();
        file.write_all(&bytes).unwrap();
        file.sync_all().unwrap();
        assert_eq!(file.metadata().unwrap().mode() & 0o7777, 0o600);
        Self { directory, digest }
    }

    fn spawn(&self) -> OwnedChild {
        OwnedChild(
            Command::new(env!("CARGO_BIN_EXE_task179-switch-observer"))
                .arg("--observe-switches")
                .arg(&self.digest)
                .current_dir(self.directory.path())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }

    fn records(&self) -> Vec<Value> {
        let file = File::open(self.directory.path().join(RECORD)).unwrap();
        let metadata = file.metadata().unwrap();
        assert_eq!(metadata.mode() & 0o7777, 0o600);
        assert_eq!(metadata.nlink(), 1);
        assert_eq!(metadata.uid(), nix::unistd::geteuid().as_raw());
        let mut bytes = Vec::new();
        file.take(RECORD_LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .unwrap();
        assert!(bytes.len() <= RECORD_LIMIT && bytes.last() == Some(&b'\n'));
        bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect()
    }

    fn attempt_reserved(&self) {
        let records = self.records();
        assert!(!records.is_empty());
        assert_eq!(records[0]["kind"], "attempt");
        assert_eq!(records[0]["input_sha256"], self.digest);
    }
}

fn indication(source: u8, destination: u8, value: bool) -> CemiFrame {
    let payload = Switch::new(value);
    CemiFrame::new(
        MessageCode::LDataInd,
        IndividualAddress::try_new(1, 2, source).unwrap(),
        Address::Group(GroupAddress::try_new(1, 2, destination).unwrap()),
        GroupValueService::Write(payload.as_bytes().to_vec()).encode(),
    )
}

#[derive(Clone, Copy)]
enum Scenario {
    Complete,
    Competing,
    MissingFeedback,
    Interrupted,
    MissingClose,
}

async fn exercise(scenario: Scenario) {
    timeout(CASE_LIMIT, async {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let selected = Observation::new(socket.local_addr().unwrap());
        let mut child = selected.spawn();
        let source = handshake(&socket).await;
        selected.attempt_reserved();
        let mut frames = vec![
            indication(7, 3, true),
            indication(8, 4, true),
            indication(7, 3, false),
            indication(8, 4, false),
        ];
        if matches!(scenario, Scenario::Competing) {
            frames[1] = indication(9, 4, true);
        }
        if matches!(scenario, Scenario::MissingFeedback) {
            frames.pop();
        }
        if matches!(scenario, Scenario::Interrupted) {
            frames.truncate(1);
        }
        let mut sequence = 0;
        for (index, frame) in frames.into_iter().enumerate() {
            let bytes = frame.serialize();
            send(&socket, source, CHANNEL, sequence, bytes.clone()).await;
            ack(&socket, sequence).await;
            if index == 0 && matches!(scenario, Scenario::Complete) {
                // The identical IP retransmission is acknowledged and suppressed.
                send(&socket, source, CHANNEL, sequence, bytes).await;
                ack(&socket, sequence).await;
                sequence += 1;
                send(
                    &socket,
                    source,
                    CHANNEL,
                    sequence,
                    indication(9, 5, true).serialize(),
                )
                .await;
                ack(&socket, sequence).await;
            }
            sequence += 1;
            if matches!(scenario, Scenario::Interrupted) {
                // The strict ACK above is the only trigger for signalling our child.
                child.interrupt();
            }
            sleep(Duration::from_millis(5)).await;
        }
        close(
            &socket,
            source,
            if matches!(scenario, Scenario::MissingClose) {
                Close::Missing
            } else {
                Close::Good
            },
        )
        .await;
        let status = child.exit().await;
        assert_eq!(
            status.code(),
            Some(if matches!(scenario, Scenario::Complete) {
                0
            } else {
                1
            })
        );
        let mut extra = [0; 2048];
        assert!(
            timeout(Duration::from_millis(100), socket.recv_from(&mut extra))
                .await
                .is_err()
        );
        let records = selected.records();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["kind"], "attempt");
        assert_eq!(records[0]["input_sha256"], selected.digest);
        let terminal = &records[1];
        assert_eq!(terminal["kind"], "terminal");
        assert_eq!(terminal["input_sha256"], selected.digest);
        assert_eq!(terminal["physical_success"], false);
        assert_eq!(
            terminal["correlated"],
            matches!(scenario, Scenario::Complete)
        );
        assert_eq!(
            terminal["observation"],
            if matches!(scenario, Scenario::Interrupted) {
                "cancelled"
            } else {
                "complete"
            }
        );
        assert_eq!(
            terminal["gateway_close"],
            if matches!(scenario, Scenario::MissingClose) {
                "unknown"
            } else {
                "confirmed"
            }
        );
        let events = terminal["events"].as_array().unwrap();
        let expected_count = match scenario {
            Scenario::MissingFeedback => 3,
            Scenario::Interrupted => 1,
            _ => 4,
        };
        assert_eq!(events.len(), expected_count);
        for (index, event) in events.iter().enumerate() {
            assert_eq!(
                event["source"],
                if index == 1 && matches!(scenario, Scenario::Competing) {
                    "1.2.9"
                } else if index % 2 == 0 {
                    "1.2.7"
                } else {
                    "1.2.8"
                }
            );
            assert_eq!(
                event["group"],
                if index % 2 == 0 { "1/2/3" } else { "1/2/4" }
            );
            assert_eq!(event["value"], index < 2);
            assert_eq!(event["repeated"], false);
            let at = event["at_ns"].as_u64().unwrap();
            assert!(at < 500_000_000);
            if index > 0 {
                assert!(events[index - 1]["at_ns"].as_u64().unwrap() < at);
            }
        }
        assert_eq!(
            terminal["received_datagrams"],
            if matches!(scenario, Scenario::Complete) {
                6
            } else {
                expected_count
            }
        );
        assert_eq!(
            terminal["retransmissions"],
            usize::from(matches!(scenario, Scenario::Complete))
        );
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn observer_command_records_pairs_and_rejects_competing_or_missing_feedback() {
    for scenario in [
        Scenario::Complete,
        Scenario::Competing,
        Scenario::MissingFeedback,
    ] {
        exercise(scenario).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn observer_command_interruption_and_missing_close_remain_inconclusive() {
    for scenario in [Scenario::Interrupted, Scenario::MissingClose] {
        exercise(scenario).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn observer_command_existing_record_refuses_before_any_connection() {
    timeout(CASE_LIMIT, async {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let selected = Observation::new(socket.local_addr().unwrap());
        let path = selected.directory.path().join(RECORD);
        let existing = b"preexisting evidence blocker\n";
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        file.write_all(existing).unwrap();
        file.sync_all().unwrap();
        let before = file.metadata().unwrap();
        let mut child = selected.spawn();
        assert_eq!(child.exit().await.code(), Some(1));
        let mut bytes = [0; 2048];
        assert!(
            timeout(Duration::from_millis(100), socket.recv_from(&mut bytes))
                .await
                .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), existing);
        let after = fs::symlink_metadata(&path).unwrap();
        assert_eq!((before.dev(), before.ino()), (after.dev(), after.ino()));
    })
    .await
    .unwrap();
}
