use std::process::ExitCode;

use scaffold_plan::PlanError;

/// How a command ended that did what it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Done,
    /// Files the user changed were kept, and new versions lie next to them.
    KeptChanges,
    /// The project has a problem.
    NeedsAttention,
}

/// Why a command did not do what it was asked.
#[derive(Debug)]
pub(crate) enum Failure {
    /// It cannot be asked like this.
    Usage(String),
    /// It was tried and failed.
    Failed(String),
    /// The user said no.
    Cancelled,
    /// The user or the system ended it.
    Stopped,
}

impl Outcome {
    pub(crate) const fn code(self) -> u8 {
        match self {
            Self::Done => 0,
            Self::NeedsAttention => 1,
            Self::KeptChanges => 3,
        }
    }
}

impl Failure {
    pub(crate) const fn code(&self) -> u8 {
        match self {
            Self::Failed(_) | Self::Cancelled => 1,
            Self::Usage(_) => 2,
            // What shells report for a command ended by Ctrl+C.
            Self::Stopped => 130,
        }
    }

    pub(crate) fn exit_code(&self) -> ExitCode {
        ExitCode::from(self.code())
    }
}

impl From<PlanError> for Failure {
    fn from(error: PlanError) -> Self {
        match error {
            PlanError::Interrupted => Self::Stopped,
            error => Self::Failed(error.to_string()),
        }
    }
}
