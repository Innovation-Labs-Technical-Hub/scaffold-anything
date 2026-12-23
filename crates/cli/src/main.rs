//! The `scaffold` command with the templates it was built with.

use std::process::ExitCode;

fn main() -> ExitCode {
    scaffold_cli::run(std::env::args_os(), &scaffold_sources::embedded())
}
