//! What keeps the first run of the tests of the generated mobile app within
//! their time limit.

use std::fs;
use std::path::{Path, PathBuf};

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/stack/mobile/ts/expo/files/src")
}

/// The screens below a directory, as they are named in an import. Other files,
/// such as those a file manager leaves behind, are no screens.
fn screens(directory: &Path, prefix: &str) -> Vec<String> {
    let mut found = Vec::new();
    let entries = fs::read_dir(directory).unwrap_or_else(|error| panic!("{prefix}: {error}"));
    for entry in entries {
        let entry = entry.unwrap_or_else(|error| panic!("{prefix}: {error}"));
        let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            found.extend(screens(&entry.path(), &name));
        } else if matches!(
            entry.path().extension().and_then(|e| e.to_str()),
            Some("ts" | "tsx")
        ) {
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
    let screens = screens(&source().join("app"), "./app");
    assert!(!screens.is_empty(), "the app has no screen");
    for screen in screens {
        let import = format!("import '{screen}';");
        assert!(
            test.lines().any(|line| line == import),
            "screens.test.tsx does not load a screen before its tests:\n{import}"
        );
    }
}

/// The steps that remove the sample delete screens. An import of one that is
/// left behind keeps the whole file of the screen tests from running.
#[test]
fn removing_the_sample_names_the_imports_of_its_screens() {
    let readme = fs::read_to_string(source().join("../README.md")).expect("README.md");
    let (_, steps) = readme
        .split_once("## Remove the sample")
        .expect("the steps");
    let (delete, _) = steps.split_once("\n2. ").expect("a second step");
    let deleted: Vec<&str> = delete
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|path| path.strip_prefix("src/app/"))
        .collect();
    let gone: Vec<String> = screens(&source().join("app"), "./app")
        .into_iter()
        .filter(|screen| {
            deleted
                .iter()
                .any(|path| screen.starts_with(&format!("./app/{path}")))
        })
        .collect();
    assert!(!gone.is_empty(), "the first step deletes no screen");
    for screen in gone {
        let import = format!("`import '{screen}';`");
        assert!(
            steps.contains(&import),
            "the steps leave the import of a deleted screen:\n{import}"
        );
    }
}

#[test]
fn a_file_that_is_no_code_is_no_screen() {
    let app = tempfile::tempdir().expect("a directory");
    for name in [".DS_Store", "index.tsx", "route.ts"] {
        fs::write(app.path().join(name), "").expect("written");
    }
    let mut found = screens(app.path(), "./app");
    found.sort();
    assert_eq!(found, ["./app/index.tsx", "./app/route.ts"]);
}
