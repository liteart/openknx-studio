// SPDX-License-Identifier: Apache-2.0
//! One-shot installed command. Only the dedicated connected binary calls
//! this entry. Its process owns the signal mask until exit.
use super::{
    connection_check::{self, ResultKind},
    review_endpoint::delivery::{self, Captured},
};
use crate::operator_connection::review_channel::Cancellation;
use std::{ffi::OsString, io::Write, time::Instant};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Arguments,
    Diagnostic,
    Foreground,
    Admission,
    Session,
    Delivery,
    Output,
}

impl Failure {
    pub fn message(&self) -> &'static str {
        match self {
            Self::Arguments => "replacement_session.arguments: Select exactly one supported mode.",
            Self::Diagnostic => {
                "replacement_session.diagnostic: The protected check did not complete. Reconcile any retained endpoint."
            }
            Self::Foreground => {
                "replacement_session.foreground: A dedicated foreground root terminal and cancellation monitor are required."
            }
            Self::Admission => {
                "replacement_session.admission: No device session admitted. Inspect the protected store and endpoint."
            }
            Self::Session => {
                "replacement_session.uncertain: Device state is unconfirmed. Preserve the records and reconcile before further action."
            }
            Self::Delivery => {
                "replacement_session.delivery: Journal delivery is unconfirmed. Inspect both records and device state before further action."
            }
            Self::Output => {
                "replacement_session.output: The report could not be confirmed. Inspect both records before further action."
            }
        }
    }
}

enum Outcome {
    Diagnostic(ResultKind),
    Sent(String),
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn report(outcome: Outcome, mut out: impl Write) -> Result<(), Failure> {
    match outcome {
        Outcome::Diagnostic(ResultKind::InputsChecked) => writeln!(
            out,
            "replacement_check.inputs_verified: Protected host inputs checked. No connection was started."
        ),
        Outcome::Diagnostic(ResultKind::Connection {correlation, proposal_sha256})
            if digest(&correlation) && digest(&proposal_sha256) => writeln!(
                out,
                "connection_check.correlation={correlation}\nproposal_sha256={proposal_sha256}"
            ),
        Outcome::Sent(hash) if digest(&hash) => writeln!(
            out,
            "writer_journal_sha256={hash}\nreplacement_session.sent: Local send completed. Check the operator copy and verify device state separately."
        ),
        _ => return Err(Failure::Output),
    }
    .and_then(|_| out.flush())
    .map_err(|_| Failure::Output)
}

// Production always receives a Captured from the fixed installation. Test
// peers and input functions do not exist in the installed signature.
pub(crate) fn deliver(
    captured: Result<Captured, delivery::Failure>,
    cancellation: &Cancellation,
    deadline: Instant,
    #[cfg(test)] peer: std::net::SocketAddrV4,
    #[cfg(test)] input: impl FnOnce(
        Instant,
        &std::sync::atomic::AtomicBool,
    ) -> Option<knust::protocol::AuthorizeRequest>,
) -> Result<String, Failure> {
    let captured = captured.map_err(|_| Failure::Admission)?;
    if cancellation.cancelled() || Instant::now() >= deadline {
        return Err(Failure::Admission);
    }
    #[cfg(not(test))]
    require_terminal()?;
    let sent = captured.run(
        #[cfg(test)]
        peer,
        #[cfg(test)]
        input,
    );
    match sent {
        Err(delivery::Failure::Device(_)) => Err(Failure::Session),
        Err(delivery::Failure::Admission(_)) => Err(Failure::Admission),
        Err(delivery::Failure::Delivery) => Err(Failure::Delivery),
        Ok(hash) if !cancellation.cancelled() && Instant::now() < deadline && digest(&hash) => {
            Ok(hash)
        }
        Ok(_) => Err(Failure::Delivery),
    }
}

#[cfg(not(test))]
fn require_terminal() -> Result<(), Failure> {
    use nix::unistd::{getegid, geteuid, getpgrp, isatty, tcgetpgrp};
    use std::os::fd::AsFd;
    if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
        return Err(Failure::Foreground);
    }
    let (input, output, error) = (std::io::stdin(), std::io::stdout(), std::io::stderr());
    for file in [input.as_fd(), output.as_fd(), error.as_fd()] {
        if !isatty(file).unwrap_or(false) || tcgetpgrp(file).ok() != Some(getpgrp()) {
            return Err(Failure::Foreground);
        }
    }
    Ok(())
}

#[cfg(not(test))]
fn serve() -> Result<Outcome, Failure> {
    use crate::operator_connection::review_channel::Operator;
    let deadline = Operator::device_session_deadline().map_err(|_| Failure::Admission)?;
    require_terminal()?;
    let cancellation = Cancellation::default();
    let signal = cancellation.clone();
    super::foreground_signals::install(move || signal.cancel()).map_err(|_| Failure::Foreground)?;
    let admitted = delivery::installed(cancellation.clone(), deadline);
    deliver(admitted, &cancellation, deadline).map(Outcome::Sent)
}

fn select(args: Vec<OsString>) -> Result<Outcome, Failure> {
    let [mode] = args.as_slice() else {
        return Err(Failure::Arguments);
    };
    if mode == "--check-replacement" || mode == "--serve-connection-check" {
        return connection_check::run(args)
            .map(Outcome::Diagnostic)
            .map_err(|_| Failure::Diagnostic);
    }
    if mode != "--serve-reviewed-replacement" {
        return Err(Failure::Arguments);
    }
    #[cfg(not(test))]
    return serve();
    #[cfg(test)]
    Err(Failure::Foreground)
}

/// The process must exit on return. Successful output confirms only the
/// selected check or the local end of the journal transfer.
pub fn run(args: Vec<OsString>) -> Result<(), Failure> {
    let outcome = select(args)?;
    report(outcome, std::io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io, os::unix::ffi::OsStringExt};

    #[test]
    fn foreground_modes_are_disjoint_and_exact() {
        for args in [
            vec![],
            vec![OsString::from_vec(vec![0xff])],
            vec!["--check-operator-connection".into()],
            vec!["--serve-reviewed-replacement=other".into()],
            vec!["--serve-reviewed-replacement".into(), "route".into()],
            vec![
                "--serve-connection-check".into(),
                "--serve-reviewed-replacement".into(),
            ],
        ] {
            assert!(matches!(select(args), Err(Failure::Arguments)));
        }
        for diagnostic in ["--check-replacement", "--serve-connection-check"] {
            assert!(matches!(
                select(vec![diagnostic.into()]),
                Err(Failure::Diagnostic)
            ));
        }
        assert!(matches!(
            select(vec!["--serve-reviewed-replacement".into()]),
            Err(Failure::Foreground)
        ));
    }

    struct FailingWriter(bool);
    impl Write for FailingWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.0 {
                Ok(bytes.len())
            } else {
                Err(io::ErrorKind::BrokenPipe.into())
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn foreground_failure_is_explicit_on_a_bad_digest_or_failed_output() {
        let mut log = Vec::new();
        for bad in [
            "a".repeat(63),
            "A".repeat(64),
            "a".repeat(65),
            "sensitive\n".repeat(7),
        ] {
            assert_eq!(report(Outcome::Sent(bad), &mut log), Err(Failure::Output));
        }
        assert!(log.is_empty());
        for flush in [false, true] {
            assert_eq!(
                report(Outcome::Sent("3".repeat(64)), FailingWriter(flush)),
                Err(Failure::Output)
            );
        }
        report(Outcome::Sent("4".repeat(64)), &mut log).unwrap();
        assert_eq!(
            String::from_utf8(log).unwrap(),
            format!(
                "writer_journal_sha256={}\nreplacement_session.sent: Local send completed. Check the operator copy and verify device state separately.\n",
                "4".repeat(64)
            )
        );
    }

    #[test]
    fn foreground_reporting_keeps_connection_and_transfer_separate() {
        let mut out = Vec::new();
        report(
            Outcome::Diagnostic(ResultKind::Connection {
                correlation: "1".repeat(64),
                proposal_sha256: "2".repeat(64),
            }),
            &mut out,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!(
                "connection_check.correlation={}\nproposal_sha256={}\n",
                "1".repeat(64),
                "2".repeat(64)
            )
        );
        for reason in [Failure::Session, Failure::Output, Failure::Delivery] {
            assert!(!reason.message().contains("sha256="));
        }
    }
}
