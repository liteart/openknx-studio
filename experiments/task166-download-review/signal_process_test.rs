// SPDX-License-Identifier: Apache-2.0
//! Standalone harness=false proof. Signals target only owned fixture children.
#![forbid(unsafe_code)]
#[path = "macos_service/foreground_signals.rs"]
mod foreground_signals;

use nix::{
    sys::signal::{SigSet, Signal, kill},
    unistd::Pid,
};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(5);
const SELECTED: [Signal; 5] = [
    Signal::SIGINT,
    Signal::SIGTERM,
    Signal::SIGHUP,
    Signal::SIGQUIT,
    Signal::SIGTSTP,
];

fn fixture(mode: &str) {
    let mut inherited = SigSet::empty();
    inherited.add(Signal::SIGUSR1);
    if mode == "inherited" {
        inherited.add(Signal::SIGTERM);
    }
    inherited.thread_block().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let signal = Arc::clone(&calls);
    foreground_signals::install(move || {
        signal.fetch_add(1, Ordering::AcqRel);
    })
    .unwrap();
    let mask = SigSet::thread_get_mask().unwrap();
    assert!(mask.contains(Signal::SIGUSR1));
    assert!(SELECTED.iter().all(|signal| mask.contains(*signal)));
    std::thread::spawn(|| {
        let mask = SigSet::thread_get_mask().unwrap();
        assert!(mask.contains(Signal::SIGUSR1));
        assert!(SELECTED.iter().all(|signal| mask.contains(*signal)));
    })
    .join()
    .unwrap();
    if mode == "duplicate" {
        let refused = Arc::new(AtomicUsize::new(0));
        let signal = Arc::clone(&refused);
        assert!(
            foreground_signals::install(move || {
                signal.fetch_add(1, Ordering::AcqRel);
            })
            .is_err()
        );
        assert_eq!(refused.load(Ordering::Acquire), 1);
    }
    println!("READY");
    std::io::stdout().flush().unwrap();
    let deadline = Instant::now() + LIMIT;
    while calls.load(Ordering::Acquire) == 0 {
        assert!(Instant::now() < deadline, "fixture cancellation missing");
        std::thread::sleep(Duration::from_millis(1));
    }
    println!("CANCELLED");
    std::io::stdout().flush().unwrap();
    // Stay alive while the parent sends another request during simulated
    // cleanup. Only a pipe command ends this owned fixture normally.
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut byte = [0];
        let _ = sender.send(std::io::stdin().read_exact(&mut byte).map(|_| byte));
    });
    assert_eq!(receiver.recv_timeout(LIMIT).unwrap().unwrap(), [b'x']);
    assert_eq!(calls.load(Ordering::Acquire), 1);
    assert!(
        SELECTED
            .iter()
            .all(|signal| SigSet::thread_get_mask().unwrap().contains(*signal))
    );
}

struct Owned(Child);
impl Drop for Owned {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(None)) {
            return;
        }
        let _ = self.0.kill();
        // SIGKILL is sent only to our still-unreaped child, then reap it.
        let _ = self.0.wait();
    }
}

fn exercise(signal: Signal, mode: &str) {
    let mut child = Owned(
        Command::new(std::env::current_exe().unwrap())
            .args(["--signal-fixture", mode])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let output = child.0.stdout.take().unwrap();
    let (sender, receiver) = mpsc::sync_channel(2);
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(output.take(64)).lines() {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    assert_eq!(receiver.recv_timeout(LIMIT).unwrap().unwrap(), "READY");
    let pid = Pid::from_raw(i32::try_from(child.0.id()).unwrap());
    assert!(child.0.try_wait().unwrap().is_none());
    kill(pid, signal).unwrap();
    assert_eq!(receiver.recv_timeout(LIMIT).unwrap().unwrap(), "CANCELLED");
    assert!(child.0.try_wait().unwrap().is_none());
    kill(pid, Signal::SIGTERM).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    assert!(child.0.try_wait().unwrap().is_none());
    child.0.stdin.take().unwrap().write_all(b"x").unwrap();
    let deadline = Instant::now() + LIMIT;
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "owned fixture did not exit");
        std::thread::sleep(Duration::from_millis(1));
    }
    reader.join().unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [command, mode] = args.as_slice() {
        assert_eq!(command, "--signal-fixture");
        assert!(matches!(
            mode.as_str(),
            "normal" | "inherited" | "duplicate"
        ));
        fixture(mode);
        return;
    }
    assert!(args.is_empty());
    for signal in SELECTED {
        exercise(signal, "normal");
    }
    exercise(Signal::SIGTERM, "inherited");
    exercise(Signal::SIGINT, "duplicate");
}
