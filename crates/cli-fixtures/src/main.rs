//! The `scaffold` command with the fixture modules as templates. It is built
//! for tests only and never shipped.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    match scaffold_sources::read(&fixtures) {
        Ok(sources) => scaffold_cli::run(std::env::args_os(), &sources),
        Err(_) => ExitCode::FAILURE,
    }
}
