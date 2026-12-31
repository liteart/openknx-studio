// SPDX-License-Identifier: Apache-2.0
//! Synthetic owned PTYs only. Focus is injected because openpty does not
//! establish this test runner's controlling terminal or prove isolation.
use super::*;
use nix::{
    fcntl::{FcntlArg, fcntl},
    pty::openpty,
};
use std::sync::Arc;

struct TestTerminal {
    focus: Arc<AtomicBool>,
    original: Termios,
    fail_hide: bool,
    fail_restore: bool,
    flush_fail_at: Option<usize>,
    flush_calls: usize,
}
impl Terminal for TestTerminal {
    fn foreground(&mut self, _: &File) -> bool {
        self.focus.load(Ordering::Acquire)
    }
    fn flush(&mut self, file: &File) -> Result<(), Failure> {
        self.flush_calls += 1;
        if self.flush_fail_at == Some(self.flush_calls) {
            return Err(Failure::Unavailable);
        }
        termios::tcflush(file, termios::FlushArg::TCIFLUSH).map_err(|_| Failure::Unavailable)
    }
    fn set(&mut self, file: &File, value: &Termios) -> Result<(), Failure> {
        if same_restored(value, &self.original) && self.fail_restore {
            self.fail_restore = false;
            return Err(Failure::Unavailable);
        }
        if !same_restored(value, &self.original) && self.fail_hide {
            return Err(Failure::Unavailable);
        }
        termios::tcsetattr(file, SetArg::TCSANOW, value).map_err(|_| Failure::Unavailable)
    }
}

fn checked_input(
    file: &File,
    ops: &mut TestTerminal,
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<AuthorizeRequest, Failure> {
    let original = SigSet::thread_get_mask().unwrap();
    let result = on_terminal(file, ops, deadline, cancelled);
    assert_eq!(SigSet::thread_get_mask().unwrap(), original);
    result
}

fn pair() -> (File, File, TestTerminal) {
    let pair = openpty(None, None).expect("owned PTY unavailable");
    let master = File::from(pair.master);
    let slave = File::from(pair.slave);
    for file in [&master, &slave] {
        fcntl(file, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).unwrap();
    }
    let mut original = termios::tcgetattr(&slave).unwrap();
    original
        .local_flags
        .insert(LocalFlags::ECHO | LocalFlags::ICANON | LocalFlags::ISIG);
    termios::tcsetattr(&slave, SetArg::TCSANOW, &original).unwrap();
    let original = termios::tcgetattr(&slave).unwrap();
    let ops = TestTerminal {
        focus: Arc::new(AtomicBool::new(true)),
        original,
        fail_hide: false,
        fail_restore: false,
        flush_fail_at: None,
        flush_calls: 0,
    };
    (master, slave, ops)
}

fn prompt(master: &File) {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut output = Vec::new();
    let mut io = master;
    while !output.ends_with(b"Input is hidden.\r\n") && !output.ends_with(b"Input is hidden.\n") {
        assert!(Instant::now() < deadline, "owned PTY prompt timed out");
        let mut bytes = [0_u8; 128];
        match io.read(&mut bytes) {
            Ok(size) => {
                output.extend_from_slice(&bytes[..size]);
                assert!(output.len() < 512);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(PAUSE)
            }
            Err(_) => panic!("owned PTY prompt unavailable"),
        }
    }
    assert!(output.starts_with(b"device_input.prompt:"));
}

fn no_echo(master: &File) {
    let mut io = master;
    let mut bytes = [0_u8; 128];
    match io.read(&mut bytes) {
        Ok(0) => {}
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
        _ => panic!("unexpected PTY output after hidden input"),
    }
}

#[test]
fn pty_synthetic_input_is_hidden_then_original_settings_and_mask_are_restored() {
    for input in [b"12abCDef\r".as_slice(), b"00000000\n", b"FFFFFFFF\r"] {
        let (master, slave, mut ops) = pair();
        let original = ops.original.clone();
        let mask = SigSet::thread_get_mask().unwrap();
        std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                checked_input(
                    &slave,
                    &mut ops,
                    Instant::now() + Duration::from_secs(2),
                    &AtomicBool::new(false),
                )
            });
            prompt(&master);
            assert!(
                !termios::tcgetattr(&slave)
                    .unwrap()
                    .local_flags
                    .intersects(LocalFlags::ECHO | LocalFlags::ECHONL)
            );
            let mut io = &master;
            io.write_all(input).unwrap();
            let request = worker.join().unwrap().unwrap();
            // The public type is opaque and redacted. Do not encode a key.
            assert_eq!(
                format!("{request:?}"),
                "AuthorizeRequest { key: [REDACTED] }"
            );
        });
        assert!(same_restored(
            &termios::tcgetattr(&slave).unwrap(),
            &original
        ));
        assert_eq!(SigSet::thread_get_mask().unwrap(), mask);
        no_echo(&master);
    }
}

#[test]
fn pty_invalid_or_interrupted_attempts_restore_without_retry_or_echo() {
    for input in [
        b" 12345678\r".as_slice(),
        b"1234567\r",
        b"123456789\r",
        b"1234567g\r",
        // Both common erase bytes would yield a valid line in an editor.
        // The one-use reader has no line editing and must reject both.
        b"123x\x0845678\r",
        b"123x\x7f45678\r",
        b"12345678\rX",
        b"\x03",
        b"\x1a",
    ] {
        let (master, slave, mut ops) = pair();
        let original = ops.original.clone();
        let result = std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                checked_input(
                    &slave,
                    &mut ops,
                    Instant::now() + Duration::from_secs(2),
                    &AtomicBool::new(false),
                )
            });
            prompt(&master);
            let mut io = &master;
            io.write_all(input).unwrap();
            worker.join().unwrap().err().unwrap()
        });
        if input == b"\x03" || input == b"\x1a" {
            assert_eq!(result, Failure::Interrupted);
        } else {
            assert_eq!(result, Failure::Invalid);
        }
        assert!(same_restored(
            &termios::tcgetattr(&slave).unwrap(),
            &original
        ));
        no_echo(&master);
    }
}

#[test]
fn pty_queued_input_is_discarded_and_cancellation_restores() {
    let (master, slave, mut ops) = pair();
    // Queue synthetic bytes while echo is already disabled. Nothing queued
    // before the prompt may become an implicit default or prior attempt.
    let queued = hidden(&ops.original);
    termios::tcsetattr(&slave, SetArg::TCSANOW, &queued).unwrap();
    ops.original = termios::tcgetattr(&slave).unwrap();
    let mut io = &master;
    io.write_all(b"87654321\r").unwrap();
    let cancelled = AtomicBool::new(false);
    std::thread::scope(|threads| {
        let worker = threads.spawn(|| {
            checked_input(
                &slave,
                &mut ops,
                Instant::now() + Duration::from_secs(2),
                &cancelled,
            )
        });
        prompt(&master);
        std::thread::sleep(Duration::from_millis(20));
        assert!(
            !worker.is_finished(),
            "queued bytes must not satisfy the prompt"
        );
        cancelled.store(true, Ordering::Release);
        assert_eq!(worker.join().unwrap().err(), Some(Failure::Cancelled));
    });
    assert!(same_restored(&termios::tcgetattr(&slave).unwrap(), &queued));
}

#[test]
fn pty_focus_and_hidden_mode_changes_fail_closed_and_restore() {
    for mode in ["focus", "changed"] {
        let (master, slave, mut ops) = pair();
        let original = ops.original.clone();
        let focus = ops.focus.clone();
        std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                checked_input(
                    &slave,
                    &mut ops,
                    Instant::now() + Duration::from_secs(2),
                    &AtomicBool::new(false),
                )
            });
            prompt(&master);
            if mode == "focus" {
                focus.store(false, Ordering::Release);
            } else {
                let mut altered = termios::tcgetattr(&slave).unwrap();
                altered.local_flags.insert(LocalFlags::ECHONL);
                termios::tcsetattr(&slave, SetArg::TCSANOW, &altered).unwrap();
            }
            let failure = worker.join().unwrap().err().unwrap();
            assert_eq!(
                failure,
                if mode == "focus" {
                    Failure::Foreground
                } else {
                    Failure::Changed
                }
            );
        });
        assert!(same_restored(
            &termios::tcgetattr(&slave).unwrap(),
            &original
        ));
    }
}

#[test]
fn pty_setup_and_managed_restore_failures_never_return_a_request() {
    for restoration in [false, true] {
        let (master, slave, mut ops) = pair();
        let original = ops.original.clone();
        ops.fail_hide = !restoration;
        ops.fail_restore = restoration;
        std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                checked_input(
                    &slave,
                    &mut ops,
                    Instant::now() + Duration::from_secs(2),
                    &AtomicBool::new(false),
                )
            });
            if restoration {
                prompt(&master);
                let mut io = &master;
                io.write_all(b"1234abcd\r").unwrap();
            }
            assert_eq!(
                worker.join().unwrap().err(),
                Some(if restoration {
                    Failure::Restore
                } else {
                    Failure::Unavailable
                })
            );
        });
        // A managed restore fault is reported even though Drop retries it.
        assert!(same_restored(
            &termios::tcgetattr(&slave).unwrap(),
            &original
        ));
    }
}

#[test]
fn pure_clock_cancellation_and_exact_numeric_parsing_have_no_defaults() {
    let now = Instant::now();
    let cancelled = AtomicBool::new(false);
    let mut gate = Gate::new(now, now + Duration::from_secs(60));
    assert_eq!(gate.deadline, now + WINDOW);
    assert_eq!(gate.check(now + WINDOW, &cancelled), Err(Failure::Expired));
    let mut gate = Gate::new(now, now + Duration::from_secs(1));
    assert_eq!(
        gate.check(now - Duration::from_nanos(1), &cancelled),
        Err(Failure::Expired)
    );
    cancelled.store(true, Ordering::Release);
    assert_eq!(gate.check(now, &cancelled), Err(Failure::Cancelled));
    assert_eq!(*parse(b"12abCDef").unwrap(), 0x12ab_cdef);
    assert_eq!(*parse(b"00000000").unwrap(), 0);
    assert!(parse(b"").is_err());
    assert!(parse(b"1234567").is_err());
    assert!(parse(b"1234567 ").is_err());
}

#[test]
fn pty_expiry_and_initial_focus_denial_never_accept_input() {
    let (_master, slave, mut ops) = pair();
    let original = ops.original.clone();
    assert_eq!(
        checked_input(&slave, &mut ops, Instant::now(), &AtomicBool::new(false)).err(),
        Some(Failure::Expired)
    );
    ops.focus.store(false, Ordering::Release);
    assert_eq!(
        checked_input(
            &slave,
            &mut ops,
            Instant::now() + WINDOW,
            &AtomicBool::new(false)
        )
        .err(),
        Some(Failure::Foreground)
    );
    assert!(same_restored(
        &termios::tcgetattr(&slave).unwrap(),
        &original
    ));
}

#[test]
fn pty_discard_failures_still_attempt_verified_terminal_restoration() {
    for failure in [1, 2] {
        let (master, slave, mut ops) = pair();
        let original = ops.original.clone();
        ops.flush_fail_at = Some(failure);
        std::thread::scope(|threads| {
            let worker = threads.spawn(|| {
                checked_input(
                    &slave,
                    &mut ops,
                    Instant::now() + Duration::from_secs(2),
                    &AtomicBool::new(false),
                )
            });
            if failure == 2 {
                prompt(&master);
                let mut io = &master;
                io.write_all(b"1234abcd\r").unwrap();
            }
            assert_eq!(
                worker.join().unwrap().err(),
                Some(if failure == 1 {
                    Failure::Unavailable
                } else {
                    Failure::Restore
                })
            );
        });
        assert!(same_restored(
            &termios::tcgetattr(&slave).unwrap(),
            &original
        ));
    }
}

#[test]
fn pty_malformed_line_stays_hidden_through_the_single_return() {
    let (master, slave, mut ops) = pair();
    let original = ops.original.clone();
    std::thread::scope(|threads| {
        let worker = threads.spawn(|| {
            checked_input(
                &slave,
                &mut ops,
                Instant::now() + Duration::from_secs(2),
                &AtomicBool::new(false),
            )
        });
        prompt(&master);
        let mut io = &master;
        io.write_all(b" ").unwrap();
        std::thread::sleep(Duration::from_millis(20));
        assert!(!worker.is_finished());
        assert!(
            !termios::tcgetattr(&slave)
                .unwrap()
                .local_flags
                .intersects(LocalFlags::ECHO | LocalFlags::ECHONL)
        );
        io.write_all(b"12345678\r").unwrap();
        assert_eq!(worker.join().unwrap().err(), Some(Failure::Invalid));
    });
    no_echo(&master);
    assert!(same_restored(
        &termios::tcgetattr(&slave).unwrap(),
        &original
    ));
}
