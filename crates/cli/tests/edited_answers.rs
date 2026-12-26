//! Answers of a project that somebody edited, instead of asking for a project
//! with other answers.

mod support;

use std::fs;

use support::{ANSWERS, assert_same, done, edit, picture, project, read, scaffold, write};

/// Scenario: answers-file: Edited answers of a project
#[test]
fn edited_answers_are_refused_before_anything_is_written_or_deleted() {
    // One changes a file of the project, one takes a whole app out of it, one
    // leaves an answer out, one names another generator, and one hides the
    // other answer behind a comment.
    for (from, to) in [
        ("license = \"mit\"", "license = \"apache-2.0\""),
        (
            "platforms = [\"backend\", \"web\"]",
            "platforms = [\"backend\"]",
        ),
        ("name = \"demo\"\n", ""),
        ("version = \"", "version = \"9."),
        ("license = \"mit\"", "license = \"apache-2.0\" # ours"),
    ] {
        let space = project();
        let root = space.path().join("demo");
        let answers = read(&root, ANSWERS);
        edit(&root, ANSWERS, from, to);
        write(space.path(), "same.toml", "schema = 1\n");
        let before = picture(space.path());
        for arguments in [
            &["new", "demo", "--default"][..],
            &["new", "demo", "--answers", "same.toml"],
            &["new", "demo", "--default", "--dry-run"],
        ] {
            let ran = scaffold(space.path(), arguments);
            assert_eq!(ran.code, Some(1), "{to}: {ran:?}");
            assert_eq!(ran.stdout, "", "{to}");
            for said in [
                ANSWERS,
                "other answers",
                "`[generator]`",
                "from Git",
                "create another project",
            ] {
                assert!(ran.stderr.contains(said), "{to}: {said}: {ran:?}");
            }
            assert_same(&picture(space.path()), &before);
        }
        // What the message says to do: the answers count, not their form.
        write(&root, ANSWERS, &format!("# Put back\n{answers}"));
        done(space.path(), &["new", "demo", "--default"]);
    }
}

/// Scenario: answers-file: Answers that cannot be read any more
#[test]
fn a_mistake_in_the_stored_answers_is_named() {
    let space = project();
    let root = space.path().join("demo");
    edit(&root, ANSWERS, "license = \"mit\"", "license = ");
    let before = picture(space.path());
    let ran = scaffold(space.path(), &["new", "demo", "--default"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    for said in [ANSWERS, "it is not valid TOML", "license = "] {
        assert!(ran.stderr.contains(said), "{said}: {ran:?}");
    }
    assert_same(&picture(space.path()), &before);
    // What the message says is wrong, repaired by hand.
    edit(&root, ANSWERS, "license = ", "license = 'mit'");
    done(space.path(), &["new", "demo", "--default"]);
}

/// The same answers as another program or a person may write them.
fn in_other_words(answers: &str) -> [String; 3] {
    let formatted = answers
        .replace("[\"backend\", \"web\"]", "[\n    'backend',\n    'web',\n]")
        .replace(" = ", "=")
        .replace("\n[", "\n\n\n[");
    let commented = answers.replace("\n[project]\n", "\n[project] # ours\n");
    let texts = [answers.replace('\n', "\r\n"), formatted, commented];
    assert!(texts.iter().all(|text| text != answers));
    texts
}

/// Scenario: answers-file: Same answers in another form
#[test]
fn the_form_of_the_answers_belongs_to_the_user() {
    let made = project();
    support::record_other_answers(&made.path().join("demo"));
    for text in in_other_words(&read(&made.path().join("demo"), ANSWERS)) {
        let space = project();
        let root = space.path().join("demo");
        support::record_other_answers(&root);
        write(&root, ANSWERS, &text);
        let before = picture(space.path());
        done(space.path(), &["new", "demo", "--default"]);
        assert!(read(&root, "LICENSE").contains("Apache License"));
        // The file is kept, and there is no other one to compare it with.
        assert_eq!(read(&root, ANSWERS), text);
        assert_eq!(picture(space.path()).len(), before.len());
        let again = done(space.path(), &["new", "demo", "--default"]);
        assert!(again.stdout.contains("already is up to date"), "{again:?}");
    }
}

/// Scenario: answers-file: Untouched answers of a project
#[test]
fn a_project_with_untouched_answers_is_brought_up_to_date() {
    let space = project();
    let root = space.path().join("demo");
    let before = picture(space.path());
    support::record_other_answers(&root);
    fs::remove_file(root.join(".editorconfig")).expect("removed");
    done(space.path(), &["new", "demo", "--default"]);
    assert!(read(&root, "LICENSE").contains("Apache License"));
    let now = picture(space.path());
    assert_eq!(now.len(), before.len());
    assert!(now.contains_key("demo/.editorconfig"));
}
