// SPDX-License-Identifier: Apache-2.0
//! Rehearse HTTP with a software peer or a disposable capture endpoint.
//! No installed service, real browser, physical authenticator or device.
use super::*;
use crate::operator_browser::{json, read_exact, unique_json, write_frame};
use serde_json::Value;
use std::{
    io::{Read, Write},
    net::{Shutdown, SocketAddr, TcpStream},
    os::unix::net::UnixStream,
    path::PathBuf,
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};

const SECRET: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const DIGEST: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SUBMISSION: &[u8] = br#"{ "credential": {"synthetic": true} }"#;

fn ready() -> Value {
    let expires = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 60;
    json!({"schema":1,"status":"replacement_ready","physical_authorization":false,
        "proposal_digest":DIGEST,"proposal":"synthetic private proposal", "effects":"synthetic effects",
        "recovery":"synthetic manual recovery","expires_at_utc_seconds":expires,
        "options":{"publicKey":{"challenge":"synthetic"}}})
}

#[derive(Clone, Copy)]
enum Outcome {
    DeviceRecorded,
    Recorded,
    WrongDigest,
    Lost,
    NoSubmission,
}

fn read_body(stream: &mut UnixStream, deadline: Instant) -> Result<Vec<u8>, Error> {
    let mut size = [0; 4];
    read_exact(stream, &mut size, deadline)?;
    let size = u32::from_be_bytes(size) as usize;
    assert!(size > 0 && size <= 32768);
    let mut body = vec![0; size];
    read_exact(stream, &mut body, deadline)?;
    Ok(body)
}

fn software_peer(mut stream: UnixStream, view: Value, outcome: Outcome) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let begin = read_body(&mut stream, deadline).unwrap();
        assert_eq!(
            unique_json::<Value>(&begin).unwrap(),
            json!({"schema":1,"operation":"begin_replacement"})
        );
        write_frame(&mut stream, &view, deadline).unwrap();
        if matches!(outcome, Outcome::NoSubmission) {
            assert_eq!(read_body(&mut stream, deadline), Err(Error::Io));
            return;
        }
        assert_eq!(read_body(&mut stream, deadline).unwrap(), SUBMISSION);
        // The client must close its write half, disallowing a second assertion.
        assert_eq!(read_exact(&mut stream, &mut [0], deadline), Err(Error::Io));
        if !matches!(outcome, Outcome::Lost) {
            let digest = if matches!(outcome, Outcome::WrongDigest) {
                "c".repeat(64)
            } else {
                DIGEST.into()
            };
            let (schema, status) = if matches!(outcome, Outcome::DeviceRecorded) {
                (2, "device_replacement_recorded")
            } else {
                (1, "replacement_recorded")
            };
            write_frame(
                &mut stream,
                &json!({"schema":schema,"status":status,"proposal_digest":digest}),
                deadline,
            )
            .unwrap();
        }
    })
}

pub(crate) struct Fixture {
    address: SocketAddr,
    bootstrap: PathBuf,
    pub(crate) deadline: Instant,
    browser: JoinHandle<Result<(), Error>>,
    service: Option<JoinHandle<()>>,
}

impl Fixture {
    fn new(outcome: Outcome, lifetime: Duration) -> Self {
        let deadline = Instant::now() + lifetime;
        let (client, service) = UnixStream::pair().unwrap();
        let service = software_peer(service, ready(), outcome);
        let (client, ready) = Client::synthetic_until(client, deadline).unwrap();
        let mut fixture = Self::from_capture(client, ready);
        fixture.service = Some(service);
        fixture
    }

    // Test-only alternative to present(): retain its real serve loop and
    // bootstrap, using ephemeral IPv4 loopback without opening Safari.
    pub(crate) fn from_capture(client: Client, ready: Vec<u8>) -> Self {
        let deadline = client.deadline();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        assert!(
            matches!(address, SocketAddr::V4(value) if *value.ip() == std::net::Ipv4Addr::LOCALHOST && value.port() != 0)
        );
        let bootstrap = Bootstrap::create(SECRET).unwrap();
        let path = bootstrap.fixture_path();
        assert!(path.is_file());
        let bridge = Bridge::new(ready, SECRET.into(), deadline).unwrap();
        let browser =
            std::thread::spawn(move || serve(listener, client, bridge, bootstrap, deadline));
        Self {
            address,
            bootstrap: path,
            deadline,
            browser,
            service: None,
        }
    }

    fn request(&self, bytes: &[u8]) -> Vec<u8> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero());
        let mut stream =
            TcpStream::connect_timeout(&self.address, remaining.min(Duration::from_secs(1)))
                .unwrap();
        stream
            .set_read_timeout(Some(remaining.min(Duration::from_secs(3))))
            .unwrap();
        stream
            .set_write_timeout(Some(remaining.min(Duration::from_secs(3))))
            .unwrap();
        stream.write_all(bytes).unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        let mut response = Vec::new();
        // Allow the service's maximum body plus its fixed headers.
        let maximum = super::super::MAX_FRAME + 1024;
        stream
            .take((maximum + 1) as u64)
            .read_to_end(&mut response)
            .unwrap();
        assert!(response.len() <= maximum && Instant::now() < self.deadline);
        response
    }

    pub(crate) fn bootstrap_exists(&self) -> bool {
        self.bootstrap.is_file()
    }

    pub(crate) fn page(&self) {
        for (path, expected) in [
            ("/", include_bytes!("review.html").as_slice()),
            ("/browser.js", include_bytes!("review.js").as_slice()),
        ] {
            let response = self.request(
                format!("GET {path} HTTP/1.1\r\nHost: localhost:15300\r\n\r\n").as_bytes(),
            );
            assert!(response_body(&response, 200) == expected);
        }
        assert!(self.bootstrap_exists());
    }

    pub(crate) fn ceremony(&self) -> Vec<u8> {
        let response = self.request(&command("/ceremony", b"{}"));
        let body = response_body(&response, 200).to_vec();
        assert!(!self.bootstrap_exists());
        body
    }

    pub(crate) fn submit(&self, submission: &[u8]) -> Vec<u8> {
        let response = self.request(&command("/finish", submission));
        response_body(&response, 200).to_vec()
    }

    pub(crate) fn finish(self, expected: Result<(), Error>) {
        assert_eq!(self.browser.join().unwrap(), expected);
        if let Some(service) = self.service {
            service.join().unwrap();
        }
        assert!(!self.bootstrap.exists());
        assert!(!self.bootstrap.parent().unwrap().exists());
        assert!(TcpStream::connect_timeout(&self.address, Duration::from_millis(50)).is_err());
    }
}

fn post(path: &str, secret: &str, origin: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!("POST {path} HTTP/1.1\r\nHost: localhost:15300\r\nOrigin: {origin}\r\nContent-Type: application/json\r\nX-OpenKNX-Session: {secret}\r\nContent-Length: {}\r\n\r\n", body.len()).into_bytes();
    bytes.extend_from_slice(body);
    bytes
}
fn command(path: &str, body: &[u8]) -> Vec<u8> {
    post(path, SECRET, super::super::ORIGIN, body)
}
fn response_body(response: &[u8], status: u16) -> &[u8] {
    assert!(response.starts_with(format!("HTTP/1.1 {status} ").as_bytes()));
    let offset = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .unwrap()
        + 4;
    &response[offset..]
}

#[test]
fn replacement_browser_real_http_and_unix_pair_forward_one_exact_submission() {
    let fixture = Fixture::new(Outcome::Recorded, Duration::from_secs(3));
    for path in ["/", "/browser.js"] {
        let response = fixture
            .request(format!("GET {path} HTTP/1.1\r\nHost: localhost:15300\r\n\r\n").as_bytes());
        let body = response_body(&response, 200);
        assert!(
            !body
                .windows(SECRET.len())
                .any(|window| window == SECRET.as_bytes())
        );
        assert!(
            !body
                .windows(26)
                .any(|window| window == b"synthetic private proposal")
        );
        assert!(
            String::from_utf8_lossy(&response)
                .contains("Content-Security-Policy: default-src 'none'; script-src 'self'")
        );
    }
    for request in [
        command("/finish", SUBMISSION),
        post("/ceremony", "wrong", super::super::ORIGIN, b"{}"),
        post("/ceremony", SECRET, "http://evil.invalid", b"{}"),
        b"POST /finish HTTP/1.1\r\nContent-Length: 32769\r\n\r\n".to_vec(),
        b"POST /finish HTTP/1.1\r\nContent-Length: 0\r\ncontent-length: 0\r\n\r\n".to_vec(),
    ] {
        response_body(&fixture.request(&request), 403);
        assert!(fixture.bootstrap.is_file());
    }
    let response = fixture.request(&command("/ceremony", b"{}"));
    let view: Value = unique_json(response_body(&response, 200)).unwrap();
    assert_eq!(view["proposal_digest"], DIGEST);
    assert!(
        !fixture.bootstrap.exists(),
        "bootstrap must be absent when challenge arrives"
    );
    response_body(&fixture.request(&command("/ceremony", b"{}")), 403);
    let response = fixture.request(&command("/finish", SUBMISSION));
    assert_eq!(
        unique_json::<Value>(response_body(&response, 200)).unwrap(),
        json!({"schema":1,"status":"replacement_recorded","proposal_digest":DIGEST})
    );
    fixture.finish(Ok(()));
}

#[test]
fn replacement_browser_invalid_or_missing_receipt_never_confirms_recording() {
    for (outcome, error) in [
        (Outcome::WrongDigest, Error::InvalidReply),
        (Outcome::Lost, Error::Io),
    ] {
        let fixture = Fixture::new(outcome, Duration::from_secs(3));
        response_body(&fixture.request(&command("/ceremony", b"{}")), 200);
        assert!(fixture.request(&command("/finish", SUBMISSION)).is_empty());
        fixture.finish(Err(error));
    }
}

#[test]
fn replacement_browser_pending_expiry_drops_both_transports_and_private_bootstrap() {
    let fixture = Fixture::new(Outcome::NoSubmission, Duration::from_millis(80));
    fixture.finish(Err(Error::Timeout));
}

#[test]
fn replacement_browser_removal_failure_prevents_challenge_release() {
    let fixture = Fixture::new(Outcome::NoSubmission, Duration::from_secs(3));
    std::fs::remove_file(&fixture.bootstrap).unwrap();
    assert!(fixture.request(&command("/ceremony", b"{}")).is_empty());
    fixture.finish(Err(Error::BootstrapUnavailable));
}

#[test]
fn replacement_browser_expired_service_view_cannot_create_a_browser_session() {
    let (client, service) = UnixStream::pair().unwrap();
    let mut view = ready();
    view["expires_at_utc_seconds"] = 1.into();
    let service = software_peer(service, view, Outcome::NoSubmission);
    assert!(matches!(Client::synthetic(client), Err(Error::Timeout)));
    service.join().unwrap();
}

#[test]
fn same_digest_receipt_for_another_purpose_is_invalid() {
    for (device, receipt, ok) in [
        (true, Outcome::DeviceRecorded, true),
        (false, Outcome::DeviceRecorded, false),
        (true, Outcome::Recorded, false),
    ] {
        let (client, service) = UnixStream::pair().unwrap();
        let mut view = ready();
        if device {
            view["schema"] = 2.into();
            view["status"] = "device_replacement_ready".into();
        }
        let peer = software_peer(service, view, receipt);
        let (client, _) =
            Client::synthetic_until(client, Instant::now() + Duration::from_secs(3)).unwrap();
        let result = client.finish(SUBMISSION);
        if ok {
            assert!(result.is_ok());
        } else {
            assert_eq!(result, Err(Error::InvalidReply));
        }
        peer.join().unwrap();
    }
}
