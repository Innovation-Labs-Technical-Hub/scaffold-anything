//! What keeps the first run of the tests of the generated mobile app within
//! their time limit.

use std::fs;
use std::path::{Path, PathBuf};

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/stack/mobile/ts/expo/files/src")
}

/// The files below a directory, as they are named in an import.
fn files(directory: &Path, prefix: &str) -> Vec<String> {
    let mut found = Vec::new();
    let entries = fs::read_dir(directory).unwrap_or_else(|error| panic!("{prefix}: {error}"));
    for entry in entries {
        let entry = entry.unwrap_or_else(|error| panic!("{prefix}: {error}"));
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            found.extend(files(&entry.path(), &name));
        } else {
            found.push(name);
        }
    }
    found
}

/// Scenario: typescript-mobile: Fresh project with a mobile app
///
/// The router loads a screen when a test first opens it. On a fresh install
/// that takes seconds, which count against the limit of that test.
#[test]
fn the_screens_are_loaded_before_the_first_test() {
    let test = fs::read_to_string(source().join("screens.test.tsx")).expect("screens.test.tsx");
    let screens = files(&source().join("app"), "./app");
    assert!(!screens.is_empty(), "the app has no screen");
    for screen in screens {
        let import = format!("import '{screen}';");
        assert!(
            test.lines().any(|line| line == import),
            "screens.test.tsx does not load a screen before its tests:\n{import}"
        );
    }
}
