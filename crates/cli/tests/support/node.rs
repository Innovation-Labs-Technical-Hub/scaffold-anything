//! Node.js as a user of a generated project has it, without the command.

use std::env;
use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use super::Ran;

/// Runs a script of the project with Node.js and nothing else: no other
/// program, `scaffold` included, is on its search path.
pub fn node(root: &Path, arguments: &[&str]) -> Ran {
    let searched = env::var_os("PATH").unwrap_or_default();
    let node = env::split_paths(&searched)
        .map(|directory| directory.join(format!("node{}", env::consts::EXE_SUFFIX)))
        .find(|node| node.is_file())
        .expect("the tests need Node.js");
    Command::new(node)
        .args(arguments)
        .current_dir(root)
        .env_clear()
        .envs(env::vars_os().filter(|(name, _)| is_needed_to_start(name)))
        .envs([("OPENSPEC_TELEMETRY", "0"), ("DO_NOT_TRACK", "1")])
        .envs([("HOME", root)])
        .output()
        .expect("Node.js runs")
        .into()
}

/// Windows starts no Node.js without `SystemRoot`, and a version manager that
/// stands in for `node` finds what it manages below `LOCALAPPDATA`.
fn is_needed_to_start(name: &OsStr) -> bool {
    cfg!(windows)
        && ["SystemRoot", "LOCALAPPDATA"]
            .iter()
            .any(|needed| name.eq_ignore_ascii_case(needed))
}
