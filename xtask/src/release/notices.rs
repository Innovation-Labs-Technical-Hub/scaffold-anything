//! The notices of what the toolchain links into the command, beside the
//! libraries `cargo metadata` knows.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The notices of the standard library, under the name they have in an archive.
const LIBRARY: &str = "RUST_STANDARD_LIBRARY.html";
/// The texts of the licenses of the standard library's own files.
const TEXTS: &str = "RUST_STANDARD_LIBRARY_LICENSES.txt";
/// The licenses those files are under, as the toolchain names their texts.
const LICENSES: [&str; 5] = [
    "Apache-2.0",
    "BSD-2-Clause",
    "LLVM-exception",
    "MIT",
    "Unicode-3.0",
];
/// What a Linux toolchain links that its own notices leave out: the name in the
/// archive and the copy in this repository.
const LINUX: [(&str, &str); 2] = [
    ("MUSL_COPYRIGHT.txt", "xtask/notices/musl-COPYRIGHT.txt"),
    (
        "LIBUNWIND_LICENSE.txt",
        "xtask/notices/libunwind-LICENSE.txt",
    ),
];

/// What the person who gets a Windows command agrees to for the code of the
/// Microsoft C runtime that is linked into it.
const WINDOWS: (&str, &str) = (
    "MICROSOFT_RUNTIME_TERMS.txt",
    "xtask/notices/microsoft-runtime-TERMS.txt",
);

/// The directory of the toolchain that builds here.
pub fn toolchain(root: &Path) -> Result<PathBuf, String> {
    let output = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run rustc: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().into())
}

/// The notices an archive for `target` has to hold.
fn required(target: &str) -> Vec<&'static str> {
    let mut names = vec![LIBRARY, TEXTS];
    if target.contains("linux") {
        names.extend(LINUX.map(|(name, _)| name));
    }
    if target.contains("windows") {
        names.push(WINDOWS.0);
    }
    names
}

/// Writes the notices for `target` into `directory`.
pub fn write(root: &Path, toolchain: &Path, target: &str, directory: &Path) -> Result<(), String> {
    let documents = toolchain.join("share/doc/rust");
    copy(
        &documents.join("COPYRIGHT-library.html"),
        &directory.join(LIBRARY),
    )?;
    let mut texts = String::from(
        "The texts of the licenses of the files of the Rust standard library itself.\n",
    );
    for license in LICENSES {
        let from = documents.join("licenses").join(format!("{license}.txt"));
        let text = fs::read_to_string(&from).map_err(|error| failed(&from, &error))?;
        let _ = write!(texts, "\n==> {license}\n\n{text}");
    }
    let to = directory.join(TEXTS);
    fs::write(&to, texts).map_err(|error| failed(&to, &error))?;
    if target.contains("linux") {
        for (name, from) in LINUX {
            copy(&root.join(from), &directory.join(name))?;
        }
    }
    if target.contains("windows") {
        let (name, from) = WINDOWS;
        copy(&root.join(from), &directory.join(name))?;
    }
    Ok(())
}

/// Refuses an archive that lacks a notice. `listed` is what `tar` says it holds,
/// and `directory` is the one it unpacks into.
pub fn check(listed: &str, directory: &str, target: &str) -> Result<(), String> {
    let missing: Vec<&str> = required(target)
        .into_iter()
        .filter(|name| {
            let entry = format!("{directory}/{name}");
            !listed.lines().any(|line| line.trim_end() == entry)
        })
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        let missing = missing.join(", ");
        Err(format!("the archive of {target} lacks {missing}"))
    }
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to)
        .map(|_| ())
        .map_err(|error| failed(from, &error))
}

fn failed(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests;
