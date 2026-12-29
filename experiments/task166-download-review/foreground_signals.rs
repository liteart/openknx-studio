// SPDX-License-Identifier: Apache-2.0
//! Process-lifetime cancellation for the dedicated foreground executable.
//!
//! Install on its sole thread before admission or spawning any other worker.
//! All later threads must inherit and retain this mask. The caller must not
//! inherit ignored dispositions for these signals and must exit on setup
//! failure. There is deliberately no mask restoration or reusable guard.
//! SIGKILL, SIGSTOP, aborts and process/OS failure cannot request cleanup.
#![forbid(unsafe_code)]
use nix::sys::signal::{SigSet, Signal};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unavailable;

const SIGNALS: [Signal; 5] = [
    Signal::SIGINT,
    Signal::SIGTERM,
    Signal::SIGHUP,
    Signal::SIGQUIT,
    Signal::SIGTSTP,
];
static USED: AtomicBool = AtomicBool::new(false);
type Callback = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

fn cancel(callback: &Callback) {
    // Take the callback outside the lock. A cancellation callback must only
    // latch its flag and must not panic or perform blocking cleanup itself.
    let callback = callback
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    if let Some(callback) = callback {
        callback();
    }
}

struct Observer(Callback);
impl Drop for Observer {
    fn drop(&mut self) {
        cancel(&self.0);
    }
}

/// Success acknowledges setup only. The application must still check its
/// cancellation flag before admission and at every existing safe point.
pub(crate) fn install(on_cancel: impl FnOnce() + Send + 'static) -> Result<(), Unavailable> {
    let callback: Callback = Arc::new(Mutex::new(Some(Box::new(on_cancel))));
    let result = (|| {
        if USED.swap(true, Ordering::AcqRel) {
            return Err(Unavailable);
        }
        let mut selected = SigSet::empty();
        let mut expected = SigSet::thread_get_mask().map_err(|_| Unavailable)?;
        for signal in SIGNALS {
            selected.add(signal);
            expected.add(signal);
        }
        selected.thread_block().map_err(|_| Unavailable)?;
        if SigSet::thread_get_mask().map_err(|_| Unavailable)? != expected {
            return Err(Unavailable);
        }
        let observer = Observer(Arc::clone(&callback));
        let (ready, observed) = mpsc::sync_channel(1);
        let worker = std::thread::Builder::new()
            .name("foreground-cancellation".into())
            .spawn(move || {
                let observer = observer;
                let valid = SigSet::thread_get_mask().is_ok_and(|mask| mask == expected);
                if ready.send(valid).is_err() || !valid {
                    return;
                }
                loop {
                    // Only this verified, nonempty typed set reaches nix sigwait.
                    // Ordinary wait errors and unwinding fire Observer's Drop.
                    match selected.wait() {
                        Ok(signal) if selected.contains(signal) => cancel(&observer.0),
                        _ => return,
                    }
                    // Continue consuming repeated requests after the one-shot
                    // latch, so they cannot interrupt the bounded cleanup path.
                }
            })
            .map_err(|_| Unavailable)?;
        drop(worker); // Exactly one detached observer, until process exit.
        if observed.recv_timeout(Duration::from_secs(2)) != Ok(true) {
            return Err(Unavailable);
        }
        Ok(())
    })();
    if result.is_err() {
        cancel(&callback);
    }
    result
}
