//! The `scaffold` command.
//!
//! Only `--help` and `--version` exist today. Generation arrives with the
//! engine; its behavior is specified in `openspec/specs/` first.

mod messages;

use clap::Parser;

/// Command line interface of `scaffold`.
#[derive(Debug, Parser)]
#[command(
    name = "scaffold",
    version,
    about = messages::ABOUT,
    long_about = messages::LONG_ABOUT,
    arg_required_else_help = true
)]
struct Cli {}

fn main() {
    let Cli {} = Cli::parse();
}
