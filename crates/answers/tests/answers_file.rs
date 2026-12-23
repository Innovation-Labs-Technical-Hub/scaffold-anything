//! Reading and writing the answers file.

use std::collections::BTreeMap;

use scaffold_answers::{Answers, Choice, Generator, Given, GivenError, Project, Slug};

fn answers() -> Answers {
    Answers {
        project: Project {
            name: "Đơn \"hàng\" # 1".to_owned(),
            slug: Slug::new("don-hang").expect("valid"),
            copyright_holder: "Acme \\ Ltd".to_owned(),
            year: 2026,
        },
        choices: BTreeMap::from([
            ("project.license".to_owned(), Choice::One("mit".to_owned())),
            (
                "platforms".to_owned(),
                Choice::Many(vec!["backend".to_owned(), "web".to_owned()]),
            ),
            (
                "service.api.language".to_owned(),
                Choice::One("go".to_owned()),
            ),
        ]),
    }
}

#[test]
fn stored_answers_are_read_back_unchanged() {
    let generator = Generator {
        version: "1.2.3".to_owned(),
        catalog: "ab".to_owned(),
    };
    let text = answers().to_toml(&generator);
    let given = Given::parse(&text).expect("the stored form is valid");
    assert_eq!(given.generator, Some(generator));
    assert_eq!(
        given,
        Given {
            generator: given.generator.clone(),
            ..answers().as_given()
        }
    );
}

/// Scenario: answers-file: Newer format
#[test]
fn a_newer_format_is_refused_with_the_number_that_can_be_read() {
    let error = Given::parse("schema = 2\n").expect_err("unknown format");
    assert_eq!(
        error.to_string(),
        "`schema` is 2, and this version of scaffold reads 1"
    );
    assert_eq!(Given::parse(""), Err(GivenError::SchemaMissing));
}

/// Scenario: answers-file: Line break in a name
#[test]
fn a_name_with_a_line_break_is_refused_with_its_key() {
    for (key, line) in [
        ("project.name", "name = \"a\\nb\""),
        (
            "project.copyright_holder",
            "copyright_holder = \"a\\u001Bb\"",
        ),
    ] {
        let error = Given::parse(&format!("schema = 1\n[project]\n{line}\n")).expect_err("unsafe");
        assert!(
            error.to_string().starts_with(&format!("`{key}` ")),
            "{error}"
        );
    }
}

#[test]
fn values_of_the_wrong_type_are_refused_with_their_key() {
    for (text, key) in [
        ("project = 1", "project"),
        ("project.year = \"now\"", "project.year"),
        ("project.year = 12", "project.year"),
        ("project.name = 1", "project.name"),
        ("platforms = [1]", "platforms"),
        ("baas = true", "baas"),
        ("generator.version = 1", "generator.version"),
    ] {
        match Given::parse(&format!("schema = 1\n{text}\n")) {
            Err(GivenError::Type { key: found, .. }) => assert_eq!(found, key),
            other => panic!("{text}: {other:?}"),
        }
    }
    assert!(matches!(
        Given::parse("schema = 1\ngenerator.extra = \"x\"\n"),
        Err(GivenError::UnknownKey(key)) if key == "generator.extra"
    ));
}
