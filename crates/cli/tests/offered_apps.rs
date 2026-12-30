//! The mobile and the desktop app, chosen in an answers file.

mod support;

use std::collections::BTreeSet;
use std::fs;

use scaffold_compose::Engine;
use support::{done, scaffold, space, write};

/// The platforms of the built-in catalog, each with those it needs.
fn platforms() -> Vec<(String, Vec<String>)> {
    let engine = Engine::load(&scaffold_sources::embedded(), "0.0.0").expect("the built-in one");
    let options = engine.catalog().options.iter();
    options
        .filter(|option| option.question == "platforms")
        .map(|option| (option.value.clone(), option.needs.clone()))
        .collect()
}

/// Every set of platforms, empty one first.
fn sets(platforms: &[(String, Vec<String>)]) -> Vec<BTreeSet<&str>> {
    let mut sets = vec![BTreeSet::new()];
    for (value, _) in platforms {
        let with: Vec<BTreeSet<&str>> = sets
            .iter()
            .map(|set| {
                let mut set = set.clone();
                set.insert(value.as_str());
                set
            })
            .collect();
        sets.extend(with);
    }
    sets
}

/// Scenario: question-flow: Apps chosen alone and together
/// Scenario: question-flow: App without what it needs
#[test]
fn every_set_of_platforms_is_created_or_refused_by_what_it_lacks() {
    let platforms = platforms();
    let mut created = Vec::new();
    for set in sets(&platforms) {
        let lacking: Vec<(&str, &str)> = platforms
            .iter()
            .filter(|(value, _)| set.contains(value.as_str()))
            .flat_map(|(value, needs)| needs.iter().map(move |n| (value.as_str(), n.as_str())))
            .filter(|(_, needed)| !set.contains(needed))
            .collect();
        let space = space();
        let list: Vec<String> = set.iter().map(|value| format!("\"{value}\"")).collect();
        let answers = format!("schema = 1\nplatforms = [{}]\n", list.join(", "));
        write(space.path(), "answers.toml", &answers);
        let ran = scaffold(space.path(), &["new", "demo", "--answers", "answers.toml"]);
        if lacking.is_empty() {
            assert_eq!(ran.code, Some(0), "{set:?}: {ran:?}");
            let checked = done(space.path(), &["doctor", "demo"]);
            assert_eq!(checked.stdout, "demo is in order.\n", "{set:?}");
            for app in ["mobile", "desktop"] {
                let has = space.path().join("demo/apps").join(app).is_dir();
                assert_eq!(has, set.contains(app), "{set:?}: apps/{app}");
            }
            created.push(set);
            continue;
        }
        assert_eq!(ran.code, Some(1), "{set:?}: {ran:?}");
        let named = lacking.iter().any(|(value, needed)| {
            let said = format!("`{value}` needs `{needed}`");
            ran.stderr.contains(&said)
        });
        assert!(named, "{set:?} lacks {lacking:?}: {ran:?}");
        assert_eq!(fs::read_dir(space.path()).expect("readable").count(), 1);
    }
    for apps in [&["mobile"][..], &["desktop"], &["mobile", "desktop"]] {
        let set: BTreeSet<&str> = ["backend", "web"].iter().chain(apps).copied().collect();
        assert!(created.contains(&set), "{set:?} was not created");
    }
}

#[test]
fn a_dry_run_of_both_apps_writes_nothing() {
    let space = space();
    let answers = "schema = 1\nplatforms = [\"backend\", \"web\", \"mobile\", \"desktop\"]\n";
    write(space.path(), "answers.toml", answers);
    let ran = done(
        space.path(),
        &["new", "demo", "--answers", "answers.toml", "--dry-run"],
    );
    for part in ["apps/mobile/", "apps/desktop/", "Nothing was written."] {
        assert!(ran.stdout.contains(part), "no `{part}` in {}", ran.stdout);
    }
    assert!(!space.path().join("demo").exists(), "{ran:?}");
}
