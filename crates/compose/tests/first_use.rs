//! What the README of a generated project says about its first setup, for the
//! apps that are held back too.

mod support;

use scaffold_compose::Engine;
use support::{answers, text};

/// Scenario: generated-baseline: Project with a mobile app
#[test]
fn a_project_with_a_mobile_app_names_both_blocked_scripts() {
    let engine = Engine::load(&scaffold_sources::embedded(), "0.0.0").expect("the built-in one");
    let engine = engine.with_held_back();
    let chosen = answers(&[("platforms", &["backend", "web", "mobile"])]);
    let tree = engine.generate(&chosen).expect("composed");
    let readme = text(&tree, "README.md");
    for part in [
        "`@astryxdesign/core`",
        "brings `@parcel/watcher`, whose postinstall `bun install` blocks",
    ] {
        assert!(readme.contains(part), "no `{part}` in {readme}");
    }
}
