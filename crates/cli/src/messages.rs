//! User-facing texts of the command line, kept apart from the code that uses
//! them so that translations can follow. English is the source language.

/// One-line description shown by `--help` and in usage errors.
pub const ABOUT: &str = "Create a monorepo for the stack you choose";

/// Longer description shown by `--help`.
pub const LONG_ABOUT: &str = "\
Create a monorepo for the stack you choose.

scaffold asks which platforms you want (back end, web, desktop, mobile), then the \
language, framework and libraries for each, and writes one monorepo with \
principles, specs, agent instructions and containers already in place.

Project generation is not available yet: this version only reports its \
version and this help.";
