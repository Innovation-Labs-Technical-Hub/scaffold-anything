//! What the command says about itself, for pages written from it.

use crate::args;
use crate::outcome::{Failure, Outcome};
use crate::texts::text;

/// The help of `scaffold` and of each of its commands, as `--help` prints it,
/// by the words that ask for it. It says `scaffold` on every system, however
/// the program is called there.
#[must_use]
pub fn help_of_every_command() -> Vec<(String, String)> {
    let command = args::command();
    let mut asked = vec![vec!["scaffold".to_owned()]];
    for subcommand in command.get_subcommands() {
        asked.push(vec![
            "scaffold".to_owned(),
            subcommand.get_name().to_owned(),
        ]);
    }
    asked
        .into_iter()
        .filter_map(|words| {
            let arguments = words.iter().map(String::as_str).chain(["--help"]);
            // Clap hands the help back as the error that ends the parsing.
            let help = args::command().try_get_matches_from(arguments).err()?;
            Some((words.join(" "), help.render().to_string()))
        })
        .collect()
}

/// Every exit code the command ends with, and what it means, lowest first.
#[must_use]
pub fn exit_codes() -> Vec<(u8, String)> {
    vec![
        (Outcome::Done.code(), text("exit.done")),
        (Failure::Failed(String::new()).code(), text("exit.failed")),
        (Failure::Usage(String::new()).code(), text("exit.usage")),
        (Outcome::KeptChanges.code(), text("exit.kept")),
        (Failure::Stopped.code(), text("exit.stopped")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_a_run_ends_has_its_code_named() {
        let named: Vec<u8> = exit_codes().iter().map(|(code, _)| *code).collect();
        assert_eq!(named, [0, 1, 2, 3, 130]);
        for code in [Outcome::NeedsAttention.code(), Failure::Cancelled.code()] {
            assert!(named.contains(&code), "{code}");
        }
    }
}
