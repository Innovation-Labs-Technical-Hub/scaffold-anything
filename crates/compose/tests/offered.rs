//! What the built-in catalog offers without being asked for what is held back.

use std::collections::BTreeMap;

use scaffold_answers::Choice;
use scaffold_compose::Engine;

/// Scenario: question-flow: Apps in the questions
#[test]
fn the_question_about_platforms_offers_both_apps_and_marks_neither() {
    let engine = Engine::load(&scaffold_sources::embedded(), "0.0.0").expect("the built-in one");
    let questions = engine.questions();
    let mut answers = BTreeMap::new();
    let step = loop {
        let step = questions.next(&answers).expect("answers fit");
        let step = step.expect("a question about platforms");
        if step.key == "platforms" {
            break step;
        }
        answers.insert(step.key.clone(), step.default);
    };
    let offered: Vec<&str> = step.options.iter().map(|o| o.value.as_str()).collect();
    assert_eq!(offered, ["backend", "web", "mobile", "desktop"]);
    assert_eq!(step.default.values(), ["backend", "web"]);
    for (app, not_tried) in [
        (
            "mobile",
            "built its iOS app and never opened it, and used no real phone",
        ),
        ("desktop", "signed in with it on Windows only"),
    ] {
        let id = format!("option.platforms.{app}.reason");
        let reason = engine.catalog().messages.fill(&id, &[]);
        assert!(reason.contains(not_tried), "{reason}");
    }
    let many = |values: &[&str]| Choice::Many(values.iter().map(|v| (*v).to_owned()).collect());
    for app in ["mobile", "desktop"] {
        assert!(
            questions
                .check(&step, &many(&["backend", "web", app]))
                .is_ok()
        );
        for (lacking, needed) in [(["backend", app], "web"), (["web", app], "backend")] {
            let refused = questions.check(&step, &many(&lacking));
            let said = refused.expect_err("lacks what it needs").to_string();
            assert!(said.contains(&format!("needs `{needed}`")), "{said}");
        }
    }
}
