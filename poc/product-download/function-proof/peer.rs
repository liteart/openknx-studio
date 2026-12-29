// SPDX-License-Identifier: Apache-2.0
//! Compiled only beside the pinned fork's synthetic UDP test peer.
use super::assessment::{
    Correlated, Expected, Inconclusive, Selection, SwitchDeclaration, SwitchState,
};
use super::{CHANNEL, Close, WATCHDOG, ack, close, handshake, send};
use knust::protocol::{
    Address, CemiFrame, DptValue, GroupAddress, GroupValueService, IndividualAddress, MessageCode,
    Switch, dpt::DptType,
};
use knust::transport::{
    Tunnel,
    passive_group::{PassiveGroupLimits, observe_switch_writes},
};
use std::time::Duration;
use tokio::{net::UdpSocket, sync::oneshot, time::timeout};

fn group(sub: u8) -> GroupAddress {
    GroupAddress::try_new(1, 2, sub).unwrap()
}

fn device(index: u8) -> IndividualAddress {
    IndividualAddress::try_new(1, 2, index).unwrap()
}

fn expectation(starting_state: SwitchState) -> Expected {
    let switch = || SwitchDeclaration {
        dpt: DptType::Switch,
        secure_required: false,
    };
    Expected::new(Selection {
        command_group: group(3),
        feedback_group: group(4),
        command_source: device(7),
        feedback_source: device(8),
        command: switch(),
        feedback: switch(),
        starting_state,
    })
    .unwrap()
}

fn indication(source: u8, destination: u8, value: bool) -> CemiFrame {
    let payload = Switch::new(value);
    CemiFrame::new(
        MessageCode::LDataInd,
        device(source),
        Address::Group(group(destination)),
        GroupValueService::Write(payload.as_bytes().to_vec()).encode(),
    )
}

fn transitions(first: bool) -> Vec<CemiFrame> {
    vec![
        indication(7, 3, first),
        indication(8, 4, first),
        indication(7, 3, !first),
        indication(8, 4, !first),
    ]
}

#[derive(Clone, Copy)]
enum Scenario {
    Complete,
    RetryFirst,
    Cancel,
    MissingClose,
}

async fn rehearse(
    expected: Expected,
    indications: Vec<CemiFrame>,
    scenario: Scenario,
) -> Result<Correlated, Inconclusive> {
    timeout(WATCHDOG, async {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let endpoint = socket.local_addr().unwrap();
        let (interrupt, cancelled) = oneshot::channel();
        let gateway = async {
            let source = handshake(&socket).await;
            for (sequence, event) in indications.into_iter().enumerate() {
                let sequence = u8::try_from(sequence).unwrap();
                send(&socket, source, CHANNEL, sequence, event.serialize()).await;
                ack(&socket, sequence).await;
                if sequence == 0 && matches!(scenario, Scenario::RetryFirst) {
                    send(&socket, source, CHANNEL, sequence, event.serialize()).await;
                    ack(&socket, sequence).await;
                }
            }
            if matches!(scenario, Scenario::Cancel) {
                interrupt.send(()).unwrap();
            }
            let end = match scenario {
                Scenario::MissingClose => Close::Missing,
                _ => Close::Good,
            };
            close(&socket, source, end).await;
        };
        let observer = async {
            let mut tunnel = Tunnel::new_udp_with_timeout(endpoint, Duration::from_secs(1));
            tunnel.connect().await.unwrap();
            let limits = PassiveGroupLimits::new(
                Duration::from_millis(150),
                32,
                8,
                Duration::from_millis(100),
            )
            .unwrap();
            let report = observe_switch_writes(tunnel, expected.groups(), limits, async {
                let _ = cancelled.await;
            })
            .await;
            expected.assess(report)
        };
        tokio::join!(gateway, observer).1
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn both_starting_states_allow_tunnel_retries_and_unrelated_traffic() {
    use SwitchState::{Off, On};
    for (initial, first) in [(Off, On), (On, Off)] {
        let mut frames = transitions(first == On);
        frames.insert(2, indication(9, 5, false));
        let report = rehearse(expectation(initial), frames, Scenario::RetryFirst)
            .await
            .unwrap();
        let [one, two] = report.transitions();
        assert_eq!(one.state(), first);
        assert_eq!(two.state(), initial);
        assert!(one.command_at() < one.feedback_at());
        assert!(one.feedback_at() < two.command_at());
        assert!(two.command_at() < two.feedback_at());
    }
}

#[tokio::test]
async fn competing_senders_feedback_and_medium_repetitions_are_inconclusive() {
    for i in 0..4 {
        let mut frames = transitions(true);
        frames[i].source_addr = device(9);
        assert_eq!(
            rehearse(expectation(SwitchState::Off), frames, Scenario::Complete)
                .await
                .err(),
            Some(Inconclusive::SourceOrGroup)
        );
    }
    let mut frames = transitions(true);
    frames[2].control_field.repeat = true;
    assert_eq!(
        rehearse(expectation(SwitchState::Off), frames, Scenario::Complete)
            .await
            .err(),
        Some(Inconclusive::MediumRepetition)
    );
}

#[tokio::test]
async fn incomplete_or_ambiguous_sequences_do_not_prove_transitions() {
    let mut missing = transitions(true);
    missing.pop();
    let mut extra = transitions(true);
    extra.push(indication(9, 3, true));
    let mut reversed = transitions(true);
    reversed.swap(0, 1);
    let mut stale = transitions(true);
    stale[1] = indication(8, 4, false);
    for (frames, reason) in [
        (missing, Inconclusive::EventCount),
        (extra, Inconclusive::EventCount),
        (reversed, Inconclusive::SourceOrGroup),
        (stale, Inconclusive::State),
        (transitions(false), Inconclusive::State),
    ] {
        assert_eq!(
            rehearse(expectation(SwitchState::Off), frames, Scenario::Complete)
                .await
                .err(),
            Some(reason)
        );
    }
}

#[tokio::test]
async fn four_matching_indications_still_require_full_window_and_confirmed_close() {
    for (scenario, reason) in [
        (Scenario::Cancel, Inconclusive::IncompleteObservation),
        (Scenario::MissingClose, Inconclusive::GatewayClose),
    ] {
        assert_eq!(
            rehearse(expectation(SwitchState::Off), transitions(true), scenario)
                .await
                .err(),
            Some(reason)
        );
    }
}
