//! Writing a project without ever destroying anything.
//!
//! [`Target::inspect`] looks at a directory and refuses what the tool must
//! not touch. [`Plan::new`] compares it with the files a project should have.
//! [`Plan::apply`] writes exactly that plan, completely or not at all.

mod apply;
mod disk;
mod error;
mod journal;
mod plan;
mod record;
mod spelling;
mod staging;
mod target;

pub use error::PlanError;
pub use plan::{Change, Entry, Plan};
pub use record::{Record, Recorded};
pub use target::{ANSWERS_FILE, Drift, Project, State, Target, restore};
