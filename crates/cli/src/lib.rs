//! The `scaffold` command, apart from where its templates come from, so that
//! it can also run over templates made for tests.

mod args;
mod doctor;
mod new;
mod outcome;
mod project;
mod reference;
mod report;
mod stop;
mod texts;
mod wizard;
mod written;

use std::ffi::OsString;
use std::process::ExitCode;

use clap::FromArgMatches as _;
use scaffold_compose::Engine;
use scaffold_manifest::SourceFile;

use crate::args::{Arguments, Command};
use crate::outcome::Failure;
pub use crate::reference::{exit_codes, help_of_every_command};
use crate::texts::fill;

/// Runs the command with these templates.
pub fn run(arguments: impl IntoIterator<Item = OsString>, sources: &[SourceFile]) -> ExitCode {
    let parsed = args::command()
        .try_get_matches_from(arguments)
        .and_then(|matches| Arguments::from_arg_matches(&matches));
    let arguments = match parsed {
        Ok(arguments) => arguments,
        // This is also the way of `--help` and `--version`.
        Err(error) => {
            let _ = error.print();
            return ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(1));
        }
    };
    let result = match arguments.command {
        Command::Doctor(doctor) => doctor::run(&doctor.directory),
        Command::New(new) => load(sources).and_then(|engine| new::run(&engine, &new)),
    };
    match result {
        Ok(outcome) => ExitCode::from(outcome.code()),
        Err(failure) => {
            report::error(&failure);
            failure.exit_code()
        }
    }
}

fn load(sources: &[SourceFile]) -> Result<Engine, Failure> {
    Engine::load(sources, env!("CARGO_PKG_VERSION")).map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        Failure::Failed(fill("error.sources", &[("reason", &problems.join("\n"))]))
    })
}
