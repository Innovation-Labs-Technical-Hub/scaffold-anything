// Shared by the build script and the library: lists the source files in one
// order on every platform.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Directories below the root that hold sources.
const PARTS: [&str; 2] = ["catalog", "modules"];

/// Every source file below `root`: its path with `/`, and where it is.
pub fn files(root: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    for part in PARTS {
        collect(&root.join(part), part, &mut found)?;
    }
    found.sort();
    Ok(found)
}

fn collect(directory: &Path, relative: &str, found: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().into_string().map_err(|name| {
            io::Error::other(format!("{relative}/{} is not UTF-8", name.display()))
        })?;
        let path = format!("{relative}/{name}");
        // A module whose own tools were run in place leaves their output here.
        if name == "node_modules" {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(&entry.path(), &path, found)?;
        } else if kind.is_file() {
            found.push((path, entry.path()));
        } else {
            return Err(io::Error::other(format!("{path} is not a plain file")));
        }
    }
    Ok(())
}
