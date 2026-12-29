// SPDX-License-Identifier: Apache-2.0
//! One foreground controlling-terminal input, never an approval mechanism.
//! The host must already own a verified physical review and one-use authority.
//! No process-wide signal dispositions change. Terminal-generated signals are
//! read as control bytes; job-control signals are blocked only on this thread.
//! External fatal signals, SIGKILL, abort, process death and terminal loss can
//! prevent restoration. A trusted dedicated terminal/session remains required.
//! Zeroizing erases owned buffers, not kernel queues, register copies, terminal
//! emulator history, or the fork's returned request storage. No input is logged.
use knust::protocol::AuthorizeRequest;
use nix::{
    fcntl::{OFlag, open},
    sys::{
        signal::{SigSet, SigmaskHow, Signal, pthread_sigmask},
        stat::Mode,
        termios::{self, InputFlags, LocalFlags, SetArg, SpecialCharacterIndices, Termios},
    },
    unistd::{getpgrp, isatty, tcgetpgrp},
};
use std::{
    fs::File,
    io::{Read, Write},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const WINDOW: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(2);
const PROMPT:&[u8]=b"device_input.prompt: Enter eight hexadecimal authorization digits, then press Return. Input is hidden.\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    Unavailable,
    Foreground,
    Cancelled,
    Expired,
    Changed,
    Interrupted,
    Invalid,
    Io,
    Restore,
}

struct SignalMask {
    original: SigSet,
    restored: bool,
}
impl SignalMask {
    fn block() -> Result<Self, Failure> {
        let original = SigSet::thread_get_mask().map_err(|_| Failure::Unavailable)?;
        let guard = Self {
            original,
            restored: false,
        };
        let mut blocked = original;
        blocked.add(Signal::SIGTTIN);
        blocked.add(Signal::SIGTTOU);
        pthread_sigmask(SigmaskHow::SIG_SETMASK, Some(&blocked), None)
            .map_err(|_| Failure::Unavailable)?;
        if SigSet::thread_get_mask().map_err(|_| Failure::Unavailable)? != blocked {
            return Err(Failure::Changed);
        }
        Ok(guard)
    }
    fn restore(&mut self) -> Result<(), Failure> {
        pthread_sigmask(SigmaskHow::SIG_SETMASK, Some(&self.original), None)
            .map_err(|_| Failure::Restore)?;
        if SigSet::thread_get_mask().map_err(|_| Failure::Restore)? != self.original {
            return Err(Failure::Restore);
        }
        self.restored = true;
        Ok(())
    }
}
impl Drop for SignalMask {
    fn drop(&mut self) {
        if !self.restored {
            let _ = self.restore();
        }
    }
}

trait Terminal {
    fn foreground(&mut self, file: &File) -> bool;
    fn get(&mut self, file: &File) -> Result<Termios, Failure> {
        termios::tcgetattr(file).map_err(|_| Failure::Unavailable)
    }
    fn flush(&mut self, file: &File) -> Result<(), Failure> {
        termios::tcflush(file, termios::FlushArg::TCIFLUSH).map_err(|_| Failure::Unavailable)
    }
    fn set(&mut self, file: &File, value: &Termios) -> Result<(), Failure> {
        termios::tcsetattr(file, SetArg::TCSANOW, value).map_err(|_| Failure::Unavailable)
    }
}
struct Native;
impl Terminal for Native {
    fn foreground(&mut self, file: &File) -> bool {
        tcgetpgrp(file).is_ok_and(|group| group == getpgrp())
    }
}

fn hidden(original: &Termios) -> Termios {
    let mut value = original.clone();
    value.input_flags = InputFlags::empty();
    value.local_flags.remove(
        LocalFlags::ECHO
            | LocalFlags::ECHONL
            | LocalFlags::ECHOE
            | LocalFlags::ECHOK
            | LocalFlags::ECHOKE
            | LocalFlags::ECHOPRT
            | LocalFlags::ECHOCTL
            | LocalFlags::ICANON
            | LocalFlags::ISIG
            | LocalFlags::IEXTEN,
    );
    value.control_chars[SpecialCharacterIndices::VMIN as usize] = 0;
    value.control_chars[SpecialCharacterIndices::VTIME as usize] = 0;
    value
}

// A final TCIFLUSH clears kernel-maintained PENDIN after restoring ICANON.
// Compare the complete settings exactly, including every echo and control bit.
fn same_restored(actual: &Termios, expected: &Termios) -> bool {
    actual == expected
}

struct TerminalGuard<'a, T: Terminal> {
    file: &'a File,
    ops: &'a mut T,
    original: Termios,
    hidden: Termios,
    restored: bool,
}
impl<T: Terminal> TerminalGuard<'_, T> {
    fn check(&mut self) -> Result<(), Failure> {
        if !self.ops.foreground(self.file) {
            return Err(Failure::Foreground);
        }
        if self.ops.get(self.file)? != self.hidden {
            return Err(Failure::Changed);
        }
        Ok(())
    }
    fn restore(&mut self) -> Result<(), Failure> {
        let flushed = self.ops.flush(self.file).is_ok();
        let applied = self.ops.set(self.file, &self.original).is_ok();
        let post_flush = self.ops.flush(self.file).is_ok();
        let verified = self
            .ops
            .get(self.file)
            .is_ok_and(|value| same_restored(&value, &self.original));
        self.restored = flushed && applied && post_flush && verified;
        if !flushed || !self.restored {
            return Err(Failure::Restore);
        }
        Ok(())
    }
}
impl<T: Terminal> Drop for TerminalGuard<'_, T> {
    fn drop(&mut self) {
        if !self.restored {
            let _ = self.restore();
        }
    }
}

struct Gate {
    deadline: Instant,
    last: Instant,
}
impl Gate {
    fn new(now: Instant, deadline: Instant) -> Self {
        Self {
            deadline: deadline.min(now + WINDOW),
            last: now,
        }
    }
    fn check(&mut self, now: Instant, cancelled: &AtomicBool) -> Result<(), Failure> {
        if cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled);
        }
        if now < self.last || now >= self.deadline {
            return Err(Failure::Expired);
        }
        self.last = now;
        Ok(())
    }
}

fn parse(bytes: &[u8]) -> Result<Zeroizing<u32>, Failure> {
    if bytes.len() != 8 {
        return Err(Failure::Invalid);
    }
    let mut value = Zeroizing::new(0_u32);
    for byte in bytes {
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Err(Failure::Invalid),
        };
        *value = (*value << 4) | u32::from(digit);
    }
    Ok(value)
}

fn collect<T: Terminal>(
    file: &File,
    ops: &mut T,
    gate: &mut Gate,
    cancelled: &AtomicBool,
) -> Result<Zeroizing<u32>, Failure> {
    gate.check(Instant::now(), cancelled)?;
    if !ops.foreground(file) {
        return Err(Failure::Foreground);
    }
    let original = ops.get(file)?;
    // Refuse pre-existing pending-retype state rather than normalize away a
    // state we cannot reproduce exactly. Nothing has been prompted or changed.
    if original.local_flags.contains(LocalFlags::PENDIN) {
        return Err(Failure::Changed);
    }
    let hidden = hidden(&original);
    // Arm restoration before the first potentially partial settings change.
    let mut guard = TerminalGuard {
        file,
        ops,
        original,
        hidden,
        restored: false,
    };
    let result = (|| {
        guard.ops.set(file, &guard.hidden)?;
        guard.check()?;
        guard.ops.flush(file)?;
        gate.check(Instant::now(), cancelled)?;
        let mut io = file;
        let mut written = 0;
        while written < PROMPT.len() {
            guard.check()?;
            gate.check(Instant::now(), cancelled)?;
            match io.write(&PROMPT[written..]) {
                Ok(0) => return Err(Failure::Io),
                Ok(size) => written += size,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(PAUSE)
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                    return Err(Failure::Interrupted);
                }
                Err(_) => return Err(Failure::Io),
            }
        }
        let mut input = Zeroizing::new([0_u8; 8]);
        let mut count = 0;
        let mut malformed = false;
        let mut consumed = 0_usize;
        let mut chunk = Zeroizing::new([0_u8; 32]);
        loop {
            guard.check()?;
            gate.check(Instant::now(), cancelled)?;
            // Once the bounded discard budget is exhausted, keep the terminal
            // hidden until cancellation/deadline. Do not echo a continuing paste.
            if consumed == 256 {
                std::thread::sleep(PAUSE);
                continue;
            }
            let capacity = (256 - consumed).min(chunk.len());
            match io.read(&mut chunk[..capacity]) {
                Ok(0) => std::thread::sleep(PAUSE),
                Ok(size) => {
                    consumed += size;
                    guard.check()?;
                    gate.check(Instant::now(), cancelled)?;
                    for index in 0..size {
                        match chunk[index] {
                            b'\r' | b'\n' => {
                                if malformed || index + 1 != size {
                                    return Err(Failure::Invalid);
                                }
                                return parse(&input[..count]);
                            }
                            3 | 4 | 26 | 28 => return Err(Failure::Interrupted),
                            byte if !malformed && byte.is_ascii_hexdigit() && count < 8 => {
                                input[count] = byte;
                                count += 1;
                            }
                            _ => malformed = true,
                        }
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(PAUSE)
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                    return Err(Failure::Interrupted);
                }
                Err(_) => return Err(Failure::Io),
            }
        }
    })();
    // Discard unread input, then restore without waiting for output drain.
    // Restoration is attempted even if the explicit discard fails.
    guard.restore()?;
    if !guard.ops.foreground(file) {
        return Err(Failure::Foreground);
    }
    gate.check(Instant::now(), cancelled)?;
    result
}

fn on_terminal<T: Terminal>(
    file: &File,
    ops: &mut T,
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<AuthorizeRequest, Failure> {
    if !isatty(file).unwrap_or(false)
        || !file
            .metadata()
            .map_err(|_| Failure::Unavailable)?
            .file_type()
            .is_char_device()
    {
        return Err(Failure::Unavailable);
    }
    let mut gate = Gate::new(Instant::now(), deadline);
    gate.check(Instant::now(), cancelled)?;
    let mut mask = SignalMask::block()?;
    let result = collect(file, ops, &mut gate, cancelled);
    mask.restore()?;
    gate.check(Instant::now(), cancelled)?;
    if result.is_ok() && !ops.foreground(file) {
        return Err(Failure::Foreground);
    }
    result.map(|value| AuthorizeRequest::new(*value))
}

/// Foreground entry after the live operator receipt and protected journal.
pub(super) fn request(
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<AuthorizeRequest, Failure> {
    let mut gate = Gate::new(Instant::now(), deadline);
    gate.check(Instant::now(), cancelled)?;
    let file = File::from(
        open(
            "/dev/tty",
            OFlag::O_RDWR
                | OFlag::O_NONBLOCK
                | OFlag::O_CLOEXEC
                | OFlag::O_NOCTTY
                | OFlag::O_NOFOLLOW,
            Mode::empty(),
        )
        .map_err(|_| Failure::Unavailable)?,
    );
    on_terminal(&file, &mut Native, gate.deadline, cancelled)
}

use std::os::unix::fs::FileTypeExt;
#[cfg(test)]
#[path = "device_input_tests.rs"]
mod tests;
