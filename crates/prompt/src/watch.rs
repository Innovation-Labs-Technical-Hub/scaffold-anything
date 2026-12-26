//! Ends a question that cannot end itself.
//!
//! Reading a terminal that is gone gives nothing, at once. crossterm 0.29 then
//! reads again and again within one call and never returns from it, so the
//! question does not get to look whether it should stop. This looks for it.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use crate::terminal::{PATIENCE, give_back};

/// How long a question that was told to stop may take to end by itself.
const GRACE: Duration = Duration::from_secs(1);

/// Watches a question until the other end of `is_open` is dropped. Calls
/// `abandon` when the question should have ended and has not.
pub(crate) fn watch(is_open: &Receiver<()>, stop: &dyn Fn() -> bool, abandon: fn() -> !) {
    while is_still_open(is_open, PATIENCE) {
        if stop() || is_gone() {
            if is_still_open(is_open, GRACE) {
                give_back();
                abandon();
            }
            return;
        }
    }
}

/// Waits this long for the end of the question.
fn is_still_open(is_open: &Receiver<()>, time: Duration) -> bool {
    matches!(is_open.recv_timeout(time), Err(RecvTimeoutError::Timeout))
}

/// Whether nobody holds the other end of the terminal any more. The signal
/// about it goes to the first process of the session only, which can keep it to
/// itself.
#[cfg(unix)]
pub(crate) fn is_gone() -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};

    const AT_ONCE: Timespec = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let input = std::io::stdin();
    // Linux reports the end of a terminal without being asked. macOS looks at
    // nothing when nothing is asked for.
    let mut looked_at = [PollFd::new(&input, PollFlags::HUP)];
    poll(&mut looked_at, Some(&AT_ONCE)).is_ok() && looked_at[0].revents().contains(PollFlags::HUP)
}

/// Windows ends the programs of a console that is closed.
#[cfg(not(unix))]
pub(crate) fn is_gone() -> bool {
    false
}
