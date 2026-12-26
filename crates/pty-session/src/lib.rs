//! Runs a program in a pseudo-terminal, types into it and reads the screen as
//! a person would see it. For tests, and only on Linux: it relies on `setsid`
//! of util-linux to give the program a terminal of its own.

#![cfg(target_os = "linux")]
// A broken test setup has no better way to report itself.
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::must_use_candidate)] // Waiting is a use of its own.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::num::NonZero;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
pub use rustix::process::Signal;
use rustix::process::{Pid, kill_process};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, Winsize, tcgetattr, tcsetwinsize};

/// How long anything may take on a busy machine.
const PATIENCE: Duration = Duration::from_secs(30);
const PAUSE: Duration = Duration::from_millis(5);
/// How long the reader waits before it looks whether the terminal is closed.
const READ_PAUSE: Timespec = Timespec {
    tv_sec: 0,
    tv_nsec: 2_000_000,
};

/// What the program wrote, as bytes and as a screen.
struct Output {
    bytes: Vec<u8>,
    screen: vt100::Parser,
}

/// A program in its own terminal. It is killed when this is dropped.
pub struct Session {
    child: Child,
    terminal: File,
    /// Keeps the terminal alive after the program ended, to look at its mode.
    line: File,
    output: Arc<Mutex<Output>>,
    /// Takes what the program writes until it is told to stop.
    reader: Option<JoinHandle<()>>,
    is_closed: Arc<AtomicBool>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

impl Session {
    /// Starts a program in `directory`, in a terminal of this size.
    #[must_use]
    pub fn start(
        program: &str,
        arguments: &[&str],
        directory: &Path,
        variables: &[(&str, &str)],
        (columns, rows): (u16, u16),
    ) -> Self {
        // No program may hold this end, or the terminal could not be closed.
        let flags = OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC;
        let control = openpt(flags).expect("a pseudo-terminal");
        grantpt(&control).expect("granted");
        unlockpt(&control).expect("unlocked");
        let name = ptsname(&control, Vec::new()).expect("a name");
        let line = File::options()
            .read(true)
            .write(true)
            .open(name.to_str().expect("a plain name"))
            .expect("the other end");
        let output = Arc::new(Mutex::new(Output {
            bytes: Vec::new(),
            screen: vt100::Parser::new(cells(rows), cells(columns), 0),
        }));
        let end = || Stdio::from(OwnedFd::from(line.try_clone().expect("cloned")));
        tcsetwinsize(&line, winsize(columns, rows)).expect("a size");
        let child = Command::new("setsid")
            .args(["--ctty", program])
            .args(arguments)
            .current_dir(directory)
            .env_remove("NO_COLOR")
            .envs([("TERM", "xterm-256color")])
            .envs(variables.iter().copied())
            .stdin(end())
            .stdout(end())
            .stderr(end())
            .spawn()
            .expect("the program starts");
        let terminal = File::from(control);
        let mut source = terminal.try_clone().expect("cloned");
        let written = Arc::clone(&output);
        let is_closed = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&is_closed);
        let reader = thread::spawn(move || {
            let mut buffer = [0; 4096];
            while !stop.load(Ordering::Relaxed) {
                let mut wanted = [PollFd::new(&source, PollFlags::IN)];
                if !matches!(poll(&mut wanted, Some(&READ_PAUSE)), Ok(1..)) {
                    continue;
                }
                let Ok(count @ 1..) = source.read(&mut buffer) else {
                    break;
                };
                let mut output = written.lock().expect("no panic");
                output.bytes.extend_from_slice(&buffer[..count]);
                output.screen.process(&buffer[..count]);
            }
        });
        Self {
            child,
            terminal,
            line,
            output,
            reader: Some(reader),
            is_closed,
        }
    }

    /// Takes the terminal away from the program, as closing its window does.
    /// Nothing can be typed or read afterwards; the program can be waited for.
    pub fn close(&mut self) {
        self.is_closed.store(true, Ordering::Relaxed);
        if let Some(reader) = self.reader.take() {
            reader.join().expect("no panic");
        }
        // The terminal is gone once nobody holds either end of it any more.
        let nothing = || File::open("/dev/null").expect("it always exists");
        self.line = nothing();
        self.terminal = nothing();
    }

    /// Types this text. Keys without a letter are their escape sequences.
    pub fn send(&mut self, keys: &str) {
        self.terminal.write_all(keys.as_bytes()).expect("typed");
    }

    /// What is on the screen now.
    #[must_use]
    pub fn screen(&self) -> String {
        let output = self.output.lock().expect("no panic");
        output.screen.screen().contents()
    }

    /// Everything that was written, with its control sequences.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.output.lock().expect("no panic").bytes.clone()
    }

    /// Waits until the screen fits, and returns it.
    ///
    /// # Panics
    ///
    /// Shows the screen when that takes too long.
    pub fn wait_until(&self, what: &str, fits: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let screen = self.screen();
            if fits(&screen) {
                return screen;
            }
            assert!(
                start.elapsed() < PATIENCE,
                "waited for {what}; the screen shows:\n{screen}"
            );
            thread::sleep(PAUSE);
        }
    }

    /// Waits until this text is on the screen.
    pub fn wait_for(&self, text: &str) -> String {
        self.wait_until(&format!("`{text}`"), |screen| screen.contains(text))
    }

    /// Waits until this is the open question: a hint follows it, and no other
    /// question.
    pub fn wait_for_question(&self, text: &str) -> String {
        self.wait_until(&format!("the question `{text}`"), |screen| {
            let Some(start) = screen.rfind(text) else {
                return false;
            };
            let rest = screen[start + text.len()..].split_whitespace();
            let rest = rest.collect::<Vec<_>>().join(" ");
            rest.contains("Enter to accept.") && !rest.contains('?')
        })
    }

    /// Changes the size of the terminal.
    pub fn resize(&mut self, columns: u16, rows: u16) {
        let mut output = self.output.lock().expect("no panic");
        output
            .screen
            .screen_mut()
            .set_size(cells(rows), cells(columns));
        tcsetwinsize(&self.terminal, winsize(columns, rows)).expect("a size");
    }

    /// Whether the terminal shows what is typed and waits for whole lines, as
    /// a shell needs it.
    #[must_use]
    pub fn is_in_normal_mode(&self) -> bool {
        let modes = tcgetattr(&self.line).expect("the modes").local_modes;
        modes.contains(LocalModes::ECHO | LocalModes::ICANON | LocalModes::ISIG)
    }

    /// Sends a signal to the program.
    pub fn signal(&self, signal: Signal) {
        let pid = i32::try_from(self.child.id()).ok().and_then(Pid::from_raw);
        let _ = kill_process(pid.expect("a process"), signal);
    }

    /// Waits for the end of the program and returns its exit code.
    ///
    /// # Panics
    ///
    /// Shows the screen when that takes too long.
    pub fn wait(&mut self) -> Option<i32> {
        self.wait_at_most(PATIENCE)
    }

    /// The same, with a limit of its own.
    ///
    /// # Panics
    ///
    /// Shows the screen when it takes longer.
    pub fn wait_at_most(&mut self, limit: Duration) -> Option<i32> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().expect("a child") {
                // Let the reader take what is left.
                thread::sleep(PAUSE * 4);
                return status.code();
            }
            assert!(
                start.elapsed() < limit,
                "the program did not end; the screen shows:\n{}",
                self.screen()
            );
            thread::sleep(PAUSE);
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn cells(count: u16) -> NonZero<u16> {
    NonZero::new(count).expect("a terminal has at least one cell")
}

fn winsize(columns: u16, rows: u16) -> Winsize {
    Winsize {
        ws_col: columns,
        ws_row: rows,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}
