//! What the tool can offer: questions, options, texts, pinned versions and
//! the combinations that were tested.

mod catalog;
mod lock_files;
mod messages;
mod pins;
mod question;
mod readers;
mod versions;
mod workspace_lock;

pub use catalog::{Catalog, Combination};
pub use messages::Messages;
pub use pins::check_versions;
pub use question::{CatalogOption, Condition, Question, QuestionKind, Stage};
pub use versions::{Pin, Versions, is_exact};
pub use workspace_lock::{StoredLock, workspace_differences};
