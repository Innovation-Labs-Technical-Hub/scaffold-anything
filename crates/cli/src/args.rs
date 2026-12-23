use std::path::PathBuf;

use clap::{Args, CommandFactory as _, Parser, Subcommand};

use crate::texts::text;

/// The arguments of `scaffold`. Their texts are added by [`command`].
#[derive(Debug, Parser)]
#[command(name = "scaffold", version, arg_required_else_help = true)]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    New(New),
    Doctor(Doctor),
}

#[derive(Debug, Args)]
pub(crate) struct New {
    pub(crate) directory: Option<PathBuf>,
    #[arg(long, conflicts_with = "answers")]
    pub(crate) default: bool,
    #[arg(long, value_name = "FILE")]
    pub(crate) answers: Option<PathBuf>,
    #[arg(long)]
    pub(crate) dry_run: bool,
}

#[derive(Debug, Args)]
pub(crate) struct Doctor {
    #[arg(default_value = ".")]
    pub(crate) directory: PathBuf,
}

/// The command line with its texts.
pub(crate) fn command() -> clap::Command {
    let help = |command: clap::Command| {
        command
            .disable_help_flag(true)
            .arg(
                clap::Arg::new("help")
                    .short('h')
                    .long("help")
                    .action(clap::ArgAction::Help)
                    .help(text("command.help")),
            )
            .disable_help_subcommand(true)
    };
    help(Arguments::command())
        .about(text("command.about"))
        .long_about(text("command.long_about"))
        .disable_version_flag(true)
        .arg(
            clap::Arg::new("version")
                .short('V')
                .long("version")
                .action(clap::ArgAction::Version)
                .help(text("command.version")),
        )
        .mut_subcommand("new", |new| {
            help(new)
                .about(text("command.new.about"))
                .long_about(text("command.new.long_about"))
                .mut_arg("directory", |a| a.help(text("command.new.directory")))
                .mut_arg("default", |a| a.help(text("command.new.default")))
                .mut_arg("answers", |a| a.help(text("command.new.answers")))
                .mut_arg("dry_run", |a| a.help(text("command.new.dry_run")))
        })
        .mut_subcommand("doctor", |doctor| {
            help(doctor)
                .about(text("command.doctor.about"))
                .mut_arg("directory", |a| a.help(text("command.doctor.directory")))
        })
}
