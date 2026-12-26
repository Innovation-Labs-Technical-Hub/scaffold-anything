//! The generated parts of the guides and of the pages for help and contribution.

use super::parts;

fn part(name: &str) -> String {
    let parts = parts(env!("CARGO_PKG_VERSION")).expect("parts");
    parts.get(name).expect(name).clone()
}

/// Scenario: documentation-site: Combinations as answers files
#[test]
fn the_answers_page_gives_a_command_for_every_offered_combination() {
    let creation = part("creation");
    for id in [
        "defaults",
        "tenants",
        "back-end",
        "baseline",
        "apache",
        "proprietary",
    ] {
        assert!(
            creation.contains(&format!("scaffold new shop-{id} --")),
            "no {id}"
        );
    }
    assert!(!creation.contains("shop-mobile") && !creation.contains("shop-desktop"));
}

/// Scenario: documentation-site: Tasks of the repository
#[test]
fn the_tasks_page_shows_what_the_tasks_say_about_themselves() {
    let tasks = part("tasks");
    for (name, _) in crate::CHECKS {
        assert!(tasks.contains(name), "no {name}");
    }
    assert!(tasks.contains("docs browser"), "{tasks}");
    assert!(part("release-steps").contains("gate <commit>"));
}
