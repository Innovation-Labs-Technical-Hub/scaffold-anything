//! Embeds the catalog and the modules as a table of paths and bytes.

#[path = "src/walk.rs"]
mod walk;

use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../..");
    let root = root.canonicalize()?;
    let mut table = String::from("static EMBEDDED: &[(&str, &[u8])] = &[\n");
    for (path, file) in walk::files(&root)? {
        let file = file.display().to_string();
        let _ = writeln!(table, "    ({path:?}, include_bytes!({file:?})),");
    }
    table.push_str("];\n");
    for part in ["catalog", "modules"] {
        println!("cargo::rerun-if-changed={}", root.join(part).display());
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default());
    fs::write(out.join("embedded.rs"), table)
}
