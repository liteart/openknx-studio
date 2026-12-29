// SPDX-License-Identifier: Apache-2.0
// Included only in the temporary connected root_passkey::tests build.

fn device_before_material(
    device: bool,
    first_byte: u8,
) -> (
    SuccessorFixture,
    RouteLease,
    super::replacement::successor::material::Prepared,
    crate::macos_peer::ExpectedOperator,
    String,
) {
    device_before_material_until(device, first_byte, 90)
}

fn device_before_material_until(
    device: bool,
    first_byte: u8,
    seconds: u64,
) -> (
    SuccessorFixture,
    RouteLease,
    super::replacement::successor::material::Prepared,
    crate::macos_peer::ExpectedOperator,
    String,
) {
    let gateway = "10.18.5.9:3671".parse().unwrap();
    let fixture = SuccessorFixture::on_route(gateway);
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut scope = replacement_scope();
    scope.gateway = gateway;
    scope.expires_at_utc_seconds = review_clock() + seconds;
    // Independent known peer baseline, never derived from the observed image.
    let first = [first_byte];
    let mut spans = replacement_start().spans.to_vec();
    spans[0].data = &first;
    let before = Readback {
        spans: &spans,
        ..replacement_start()
    };
    let proposal = if device {
        reviewed.propose_device_replacement(scope, &before, review_clock())
    } else {
        reviewed.propose_replacement(scope, &before, review_clock())
    }
    .unwrap();
    let digest = proposal.digest().to_owned();
    let selection = selected_input_with_material(
        &fixture,
        &proposal,
        if device {
            device_material()
        } else {
            input_bytes()
        },
    );
    stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
    let uid = nix::unistd::geteuid().as_raw();
    let gid = nix::unistd::getegid().as_raw();
    stage_test_host(&fixture, gateway, uid, gid);
    let (mut lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        review_clock(),
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let policy =
        crate::macos_service::replacement_host::fixture(&mut lease, review_clock(), uid, gid)
            .unwrap();
    assert_eq!(material.is_device_replacement(), device);
    (fixture, lease, material, policy, digest)
}

fn device_before_operator(
    policy: &crate::macos_peer::ExpectedOperator,
    cancellation: &crate::operator_connection::review_channel::Cancellation,
    remaining: std::time::Duration,
) -> (
    crate::operator_connection::review_channel::Operator,
    std::os::unix::net::UnixStream,
) {
    use crate::operator_connection::review_channel::Operator;
    use std::io::Write;
    let (server, mut client) = review_sockets();
    let begin = br#"{"schema":1,"operation":"begin_replacement"}"#;
    client
        .write_all(&(begin.len() as u32).to_be_bytes())
        .unwrap();
    client.write_all(begin).unwrap();
    // Keep the write end open with exactly one frame until preparation ends.
    let operator = Operator::synthetic_until(
        server,
        policy,
        std::time::Instant::now() + remaining,
        cancellation,
    )
    .unwrap();
    (operator, client)
}

fn device_before_peer(option: Option<&str>) -> (SyntheticPeer, std::net::SocketAddrV4) {
    selected_device_peer(option, true)
}

fn selected_device_peer(
    option: Option<&str>,
    extended: bool,
) -> (SyntheticPeer, std::net::SocketAddrV4) {
    start_device_peer(option, extended, None)
}

fn start_device_peer(
    option: Option<&str>,
    extended: bool,
    replaced_port: Option<u16>,
) -> (SyntheticPeer, std::net::SocketAddrV4) {
    use std::process::{Command, Stdio};
    let mut command = Command::new(if extended {
        env!("TASK027_PLAN_SIM_EXTENDED")
    } else {
        env!("TASK027_PLAN_SIM")
    });
    command.arg("--synthetic");
    if let Some(option) = option {
        command.arg(option);
    }
    let seed = option == Some("--seed-comparison");
    let mut peer = SyntheticPeer(
        command
            .stdin(if seed || replaced_port.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(if replaced_port.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .spawn()
            .unwrap(),
    );
    if let Some(port) = replaced_port {
        use std::io::Write;
        peer.0
            .stdin
            .take()
            .unwrap()
            .write_all(&port.to_be_bytes())
            .unwrap();
    }
    if seed {
        use knx_selected_product_parser::glass_lite_plan::Step;
        use std::io::Write;
        let plan = replacement_plan(3);
        let reviewed = plan.review(plan.digest()).unwrap();
        let mut bytes = Vec::new();
        for step in reviewed.simulation_steps(REPLACEMENT_TARGET).unwrap() {
            if let Step::Memory { data, .. } = step {
                bytes.extend_from_slice(data);
            }
        }
        assert_eq!(bytes.len(), 868);
        peer.0.stdin.take().unwrap().write_all(&bytes).unwrap();
    }
    let stdout = peer.0.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let reader = std::thread::spawn(move || {
        let mut ready = String::new();
        let result = std::io::BufReader::new(stdout)
            .take(96)
            .read_line(&mut ready);
        let _ = sender.send(result.map(|_| ready));
    });
    // Process startup also imports the registered product. Allow for
    // parallel local builds without changing any service or bus timeout.
    let ready = match receiver.recv_timeout(std::time::Duration::from_secs(12)) {
        Ok(line) => line.unwrap(),
        Err(error) => {
            drop(peer);
            reader.join().unwrap();
            panic!("synthetic peer did not announce its endpoint: {error}");
        }
    };
    reader.join().unwrap();
    let mut parts = ready.split_whitespace();
    assert_eq!(parts.next(), Some("READY"));
    let gateway: std::net::SocketAddrV4 = parts.next().unwrap().parse().unwrap();
    assert_eq!(*gateway.ip(), std::net::Ipv4Addr::LOCALHOST);
    assert_ne!(gateway.port(), 0);
    assert!(parts.next().is_none());
    (peer, gateway)
}

fn device_before_no_authority(fixture: &SuccessorFixture) {
    assert!(
        !fixture
            .directory
            .path()
            .join("replacement-assertion.json")
            .exists()
    );
    for entry in std::fs::read_dir(fixture.directory.path().join("replacement-execution")).unwrap()
    {
        // A sampling fence may survive failure, but no assertion or step does.
        assert_eq!(entry.unwrap().file_name(), "sampling.pending");
    }
    fixture.unchanged();
}

#[test]
fn device_before_matches_pinned_proposal_without_challenge_and_retains_lock() {
    use crate::macos_service::review_endpoint::Endpoint;
    use crate::operator_connection::review_channel::{BeforeReport, Cancellation};
    use std::{io::Write, os::unix::net::UnixStream};
    let (_peer, gateway) = device_before_peer(None);
    let (fixture, lease, material, policy, digest) = device_before_material(true, 0);
    let parent = fixture.directory.path();
    let endpoint = Endpoint::fixture(
        parent,
        lease,
        material,
        policy,
        Cancellation::default(),
        Instant::now() + Duration::from_secs(90),
    )
    .unwrap();
    let path = parent.join("replacement.sock");
    let mut client = UnixStream::connect(&path).unwrap();
    let begin = br#"{"schema":1,"operation":"begin_replacement"}"#;
    client
        .write_all(&(begin.len() as u32).to_be_bytes())
        .unwrap();
    client.write_all(begin).unwrap();
    let handler = endpoint.admit().unwrap();
    assert!(UnixStream::connect(&path).is_err());
    let mut report = BeforeReport::default();
    let review = handler.prepare_device(gateway, &mut report).unwrap();
    assert_eq!(review.proposal_sha256(), digest);
    assert_eq!(report.cleanup.device_close, Some(true));
    assert_eq!(report.cleanup.gateway_close, Some(true));
    assert!(report.elapsed_ms.is_some());
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
    client.set_nonblocking(true).unwrap();
    assert_eq!(
        client.read(&mut [0]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    device_before_no_authority(&fixture);
    assert_eq!(
        std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    drop(review);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
}

#[test]
fn device_before_rejects_wrong_serial_profile_and_changed_protected_before_with_cleanup() {
    use crate::operator_connection::review_channel::{
        BeforeReport, Cancellation, Handler, HandlerFailure,
    };
    for option in [
        Some("--wrong-serial"),
        Some("--wrong-profile"),
        Some("--seed-comparison"),
        None,
    ] {
        let (_peer, gateway) = device_before_peer(option);
        let (fixture, lease, material, policy, _) =
            device_before_material(true, u8::from(option.is_none()));
        let cancellation = Cancellation::default();
        let (operator, mut client) =
            device_before_operator(&policy, &cancellation, std::time::Duration::from_secs(90));
        let mut report = BeforeReport::default();
        let failure = Handler::new(operator, lease, material, cancellation)
            .prepare_device(gateway, &mut report)
            .err()
            .unwrap();
        if option == Some("--seed-comparison") {
            assert_eq!(failure, HandlerFailure::Sampling(LinkFailure::Changed));
        } else if option.is_some() {
            assert_eq!(failure, HandlerFailure::Sampling(LinkFailure::Identity));
        } else {
            assert!(matches!(failure, HandlerFailure::Material(_)));
        }
        assert_eq!(report.cleanup.device_close, Some(true));
        assert_eq!(report.cleanup.gateway_close, Some(true));
        assert!(report.elapsed_ms.is_some());
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
        device_before_no_authority(&fixture);
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-execution/sampling.pending")
                .exists()
        );
    }
}

#[test]
fn device_before_uncertain_gateway_keeps_durable_fence_without_challenge() {
    use crate::operator_connection::review_channel::{
        BeforeReport, Cancellation, Handler, HandlerFailure,
    };
    let sink = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = sink.local_addr().unwrap() else {
        unreachable!()
    };
    let (fixture, lease, material, policy, _) = device_before_material(true, 0);
    let cancellation = Cancellation::default();
    let (operator, mut client) =
        device_before_operator(&policy, &cancellation, std::time::Duration::from_secs(2));
    let mut report = BeforeReport::default();
    let started = std::time::Instant::now();
    let result =
        Handler::new(operator, lease, material, cancellation).prepare_device(gateway, &mut report);
    assert!(started.elapsed() < std::time::Duration::from_secs(6));
    assert!(matches!(result, Err(HandlerFailure::Sampling(_))));
    assert_eq!(report.cleanup.gateway_close, Some(false));
    assert_eq!(report.cleanup.device_close, None);
    assert!(report.elapsed_ms.is_some());
    sink.set_nonblocking(true).unwrap();
    assert!(sink.recv(&mut [0; 128]).unwrap() > 0);
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    assert!(
        fixture
            .directory
            .path()
            .join("replacement-execution/sampling.pending")
            .is_file()
    );
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(
        RouteLease::prepared_fixture(
            &fixture.parent,
            review_clock(),
            &std::sync::atomic::AtomicBool::new(false)
        )
        .is_err()
    );
    device_before_no_authority(&fixture);
}

#[test]
fn device_before_denies_invalid_admission_material_and_transport_before_contact() {
    use crate::operator_connection::review_channel::{
        BeforeReport, Cancellation, Handler, HandlerFailure,
    };
    use std::io::Write;
    for case in [
        "purpose",
        "unbound",
        "changed",
        "expired",
        "cancelled",
        "nonloopback",
        "closed",
        "preloaded",
    ] {
        let sink = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let std::net::SocketAddr::V4(mut gateway) = sink.local_addr().unwrap() else {
            unreachable!()
        };
        let (fixture, mut lease, material, policy, _) =
            device_before_material(case != "purpose", 0);
        let cancellation = Cancellation::default();
        let (mut operator, mut client) =
            device_before_operator(&policy, &cancellation, std::time::Duration::from_secs(90));
        match case {
            "unbound" => {
                drop(lease);
                lease = RouteLease::selected_fixture(&fixture.parent, review_clock()).unwrap();
            }
            "changed" => {
                let path = fixture.directory.path().join("replacement-material.json");
                let mut bytes = std::fs::read(&path).unwrap();
                bytes.push(b'\n');
                std::fs::write(path, bytes).unwrap();
            }
            "expired" => operator.expire_for_fixture(),
            "cancelled" => cancellation.cancel(),
            "nonloopback" => gateway = "192.0.2.1:3671".parse().unwrap(),
            "closed" => client.shutdown(std::net::Shutdown::Write).unwrap(),
            "preloaded" => client.write_all(b"x").unwrap(),
            "purpose" => {}
            _ => unreachable!(),
        }
        let mut report = BeforeReport::default();
        let failure = Handler::new(operator, lease, material, cancellation)
            .prepare_device(gateway, &mut report)
            .err()
            .unwrap();
        match case {
            "cancelled" => assert_eq!(failure, HandlerFailure::Cancelled),
            "expired" | "closed" | "preloaded" => {
                assert!(matches!(failure, HandlerFailure::Operator(_)))
            }
            "unbound" | "changed" => assert!(matches!(failure, HandlerFailure::Material(_))),
            "purpose" | "nonloopback" => assert_eq!(failure, HandlerFailure::Route),
            _ => unreachable!(),
        }
        assert_eq!(report, BeforeReport::default());
        sink.set_nonblocking(true).unwrap();
        assert_eq!(
            sink.recv(&mut [0; 128]).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
        assert_eq!(
            std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        device_before_no_authority(&fixture);
    }
}
