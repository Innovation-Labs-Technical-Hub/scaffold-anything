use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Remembers that the process was told to end. It then ends at the next safe
/// moment, with everything put back.
#[derive(Debug, Clone, Default)]
pub(crate) struct Stop(Arc<AtomicBool>);

impl Stop {
    /// Listens to the signals that end a command.
    pub(crate) fn listen() -> Self {
        let stop = Self::default();
        for signal in SIGNALS {
            // Without the handler the system ends the process at once, which
            // the next run cleans up.
            let _ = signal_hook::flag::register(*signal, Arc::clone(&stop.0));
        }
        stop
    }

    pub(crate) fn is_requested(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[cfg(unix)]
const SIGNALS: &[i32] = &[
    signal_hook::consts::SIGINT,
    signal_hook::consts::SIGTERM,
    signal_hook::consts::SIGHUP,
];

#[cfg(not(unix))]
const SIGNALS: &[i32] = &[signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM];
