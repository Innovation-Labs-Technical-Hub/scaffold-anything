//! The questions as a person meets them: through a terminal.

// Windows: the sessions of `scaffold-pty-session` need a Unix pseudo-terminal.
#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use scaffold_pty_session::{Session, Signal};
use tempfile::TempDir;

const PROGRAM: &str = env!("CARGO_BIN_EXE_scaffold-fixtures");
const UP: &str = "\x1b[A";
const DOWN: &str = "\x1b[B";
const ESC: &str = "\x1b";
const ENTER: &str = "\r";
const CTRL_C: &str = "\x03";
const WIDE: (u16, u16) = (100, 60);

fn space() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a temporary directory")
}

fn start(space: &TempDir, arguments: &[&str]) -> Session {
    Session::start(PROGRAM, arguments, space.path(), &[], WIDE)
}

fn run(space: &TempDir, arguments: &[&str]) -> Output {
    Command::new(PROGRAM)
        .args(arguments)
        .current_dir(space.path())
        .output()
        .expect("the program runs")
}

/// Every file below a directory with its content.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(directory) = open.pop() {
        for entry in fs::read_dir(directory).expect("readable") {
            let path = entry.expect("readable").path();
            if path.is_dir() {
                open.push(path);
            } else {
                let name = path.strip_prefix(root).expect("below");
                let bytes = fs::read(&path).expect("readable");
                files.insert(name.to_string_lossy().into_owned(), bytes);
            }
        }
    }
    files
}

fn is_empty(space: &TempDir) -> bool {
    fs::read_dir(space.path()).expect("readable").count() == 0
}

/// Answers questions one after another: the text to wait for, the keys to send.
fn answer(session: &mut Session, answers: &[(&str, &str)]) {
    for (question, keys) in answers {
        session.wait_for_question(question);
        session.send(keys);
    }
}

const TO_THE_LICENSE: &[(&str, &str)] = &[
    ("What is the project called?", "Order Desk\r"),
    ("In which directory?", ENTER),
];

/// Scenario: question-flow: Order of the first questions
#[test]
fn identity_comes_before_the_stack() {
    let space = space();
    let mut session = start(&space, &["new"]);
    answer(&mut session, TO_THE_LICENSE);
    answer(
        &mut session,
        &[
            ("Which license?", ENTER),
            ("Who holds the copyright?", ENTER),
        ],
    );
    session.wait_for_question("Use a backend as a service?");
}

/// Scenario: answers-file: Same answers, same bytes
#[test]
fn the_terminal_the_defaults_and_a_file_give_the_same_project() {
    // Every default.
    let in_terminal = space();
    let mut session = start(&in_terminal, &["new", "shop"]);
    answer(
        &mut session,
        &[
            ("What is the project called?", ENTER),
            ("Which license?", ENTER),
            ("Who holds the copyright?", ENTER),
            ("Use a backend as a service?", ENTER),
            ("Which platforms?", ENTER),
            ("Names of the services?", ENTER),
            ("Which language? (api)", ENTER),
            ("Background jobs?", ENTER),
            ("Which services run next to it?", ENTER),
            ("Write the project?", ENTER),
        ],
    );
    assert_eq!(session.wait(), Some(0));
    let by_default = space();
    let output = run(&by_default, &["new", "shop", "--default"]);
    assert!(output.status.success(), "{output:?}");
    let project = files(&in_terminal.path().join("shop"));
    assert!(
        project.contains_key("services/api/Dockerfile"),
        "{:?}",
        project.keys()
    );
    assert_eq!(project, files(&by_default.path().join("shop")));

    // Other answers, among them some to questions that come once per service.
    let in_terminal = space();
    let mut session = start(&in_terminal, &["new"]);
    answer(&mut session, TO_THE_LICENSE);
    answer(
        &mut session,
        &[
            ("Which license?", "Apache\r"),
            ("Who holds the copyright?", "Acme\r"),
            ("Use a backend as a service?", ENTER),
            ("Which platforms?", ENTER),
            ("Names of the services?", "worker, api\r"),
            ("Which language? (api)", &format!("{DOWN}\r")),
            ("Which language? (worker)", ENTER),
            ("Which services run next to it?", &format!("{DOWN} \r")),
            ("Write the project?", ENTER),
        ],
    );
    assert_eq!(session.wait(), Some(0));
    let project = files(&in_terminal.path().join("order-desk"));
    let year = String::from_utf8_lossy(&project[".scaffold/answers.toml"])
        .lines()
        .find(|line| line.starts_with("year"))
        .expect("a year")
        .to_owned();
    let by_file = space();
    fs::write(
        by_file.path().join("scaffold.toml"),
        format!(
            "schema = 1\nservices = [\"api\", \"worker\"]\n\
             [project]\nname = \"Order Desk\"\ncopyright_holder = \"Acme\"\n\
             license = \"apache-2.0\"\n{year}\n\
             [service.api]\nlanguage = \"go\"\n\
             [infrastructure]\nservices = [\"cache\", \"database\"]\n"
        ),
    )
    .expect("written");
    let output = run(&by_file, &["new", "--answers", "scaffold.toml"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(project, files(&by_file.path().join("order-desk")));

    // And the answers a project stores make the same project once more.
    let again = space();
    let stored = in_terminal.path().join("order-desk/.scaffold/answers.toml");
    let output = run(
        &again,
        &["new", "--answers", stored.to_str().expect("text")],
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(project, files(&again.path().join("order-desk")));
}

/// Scenario: question-flow: Back one step
#[test]
fn esc_shows_the_question_before_with_its_answer() {
    let space = space();
    let mut session = start(&space, &["new"]);
    answer(&mut session, TO_THE_LICENSE);
    answer(&mut session, &[("Which license?", "apache\r")]);
    session.wait_for_question("Who holds the copyright?");
    session.send(ESC);
    let screen = session.wait_for_question("Which license?");
    assert!(screen.contains("> Apache License 2.0"), "{screen}");
    // Once more, to a question answered by typing.
    session.send(ESC);
    let screen = session.wait_for_question("In which directory?");
    assert!(screen.contains("> order-desk"), "{screen}");
    // What is asked again is on the screen once.
    assert_eq!(screen.matches("In which directory?").count(), 1, "{screen}");
    // The answers given before are still there on the way forward.
    session.send(ENTER);
    session.wait_for_question("Which license?");
    session.send(ENTER);
    session.wait_for_question("Who holds the copyright?");
    session.send(ESC);
    let screen = session.wait_for_question("Which license?");
    assert!(screen.contains("> Apache License 2.0"), "{screen}");
}

/// Scenario: question-flow: Back from the review
#[test]
fn the_last_question_returns_from_the_review() {
    let space = space();
    let mut session = start(&space, &["new", "shop"]);
    answer(
        &mut session,
        &[
            ("What is the project called?", ENTER),
            ("Which license?", ENTER),
            ("Who holds the copyright?", ENTER),
            ("Use a backend as a service?", &format!("{DOWN}\r")),
            ("Which provider?", ENTER),
            ("How do users sign in?", ENTER),
            ("Take payments?", ENTER),
            ("How is it observed?", "none\r"),
        ],
    );
    let screen = session.wait_for_question("Write the project?");
    assert!(screen.contains("Provider One"), "{screen}");
    session.send(ESC);
    let screen = session.wait_for_question("How is it observed?");
    assert!(screen.contains("> None"), "{screen}");
    session.send(&format!("{UP}\r"));
    session.wait_for_question("Write the project?");
    session.send(ENTER);
    assert_eq!(session.wait(), Some(0));
    let answers = fs::read_to_string(space.path().join("shop/.scaffold/answers.toml"));
    let answers = answers.expect("written");
    assert!(answers.contains("observability = \"basic\""), "{answers}");
}

/// Scenario: question-flow: User cancels at review
#[test]
fn declining_the_review_writes_nothing() {
    let space = space();
    let mut session = start(&space, &["new", "shop"]);
    answer(
        &mut session,
        &[
            ("What is the project called?", ENTER),
            ("Which license?", ENTER),
            ("Who holds the copyright?", ENTER),
            ("Use a backend as a service?", "yes\r"),
            ("Which provider?", ENTER),
            ("How do users sign in?", ENTER),
            ("Take payments?", ENTER),
            ("How is it observed?", ENTER),
            ("Write the project?", &format!("{UP}\r")),
        ],
    );
    assert_eq!(session.wait(), Some(1));
    assert!(is_empty(&space));
}

/// Scenario: question-flow: Typing selects
#[test]
fn typing_moves_to_the_option_that_begins_so() {
    let space = space();
    let mut session = start(&space, &["new"]);
    answer(&mut session, TO_THE_LICENSE);
    session.wait_for("> MIT License");
    session.send("apa");
    let screen = session.wait_for("> Apache License 2.0");
    assert!(!screen.contains("> MIT"), "{screen}");
    assert!(screen.contains("patent grant"), "{screen}");
}

/// Scenario: question-flow: Narrow terminal
#[test]
fn everything_can_be_read_in_forty_columns() {
    let space = space();
    let mut session = Session::start(PROGRAM, &["new"], space.path(), &[], (40, 12));
    answer(&mut session, TO_THE_LICENSE);
    let screen = session.wait_for_question("Which license?");
    assert!(screen.contains("> MIT License (default)"), "{screen}");
    session.send(DOWN);
    let screen = session.wait_for("> Apache License 2.0");
    // The hint is longer than a line and is broken, not cut off.
    let text = screen.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        text.contains("Permissive, with a patent grant."),
        "{screen}"
    );
    assert!(
        text.contains("Arrows or typing to choose, Enter to accept. Esc to go back."),
        "{screen}"
    );
    // A terminal that becomes narrower while a question is open.
    session.resize(24, 12);
    let screen = session.wait_until("a narrower question", |screen| {
        screen.lines().all(|line| line.chars().count() <= 24)
            && screen.contains("> Apache License 2.0")
            && screen.contains("Esc to go back.")
    });
    assert!(screen.contains("Which license?"), "{screen}");
}

/// Scenario: question-flow: Without color
#[test]
fn without_color_marks_still_say_what_is_what() {
    let with_color = |variables: &[(&str, &str)]| {
        let space = space();
        let mut session = Session::start(PROGRAM, &["new"], space.path(), variables, WIDE);
        answer(&mut session, TO_THE_LICENSE);
        let screen = session.wait_for_question("Which license?");
        assert!(screen.contains("> MIT License (default)"), "{screen}");
        assert!(screen.contains("  Apache License 2.0"), "{screen}");
        let bytes = String::from_utf8_lossy(&session.bytes()).into_owned();
        // Color codes are ESC [ numbers m; a bare reset is harmless.
        bytes
            .split("\x1b[")
            .skip(1)
            .filter_map(|rest| rest.split_once('m').map(|(code, _)| code))
            .any(|code| {
                code.chars().all(|c| c.is_ascii_digit() || c == ';')
                    && code != "0"
                    && !code.is_empty()
            })
    };
    assert!(with_color(&[]));
    assert!(!with_color(&[("NO_COLOR", "1")]));
}

/// Scenario: question-flow: Ctrl+C at a question
#[test]
fn ctrl_c_at_any_question_leaves_nothing_behind() {
    let questions: &[(&str, &str)] = &[
        ("What is the project called?", "Order Desk\r"),
        ("In which directory?", ENTER),
        ("Which license?", ENTER),
        ("Who holds the copyright?", ENTER),
        ("Use a backend as a service?", ENTER),
        ("Which platforms?", ENTER),
        ("Names of the services?", ENTER),
        ("Which language? (api)", ENTER),
        ("Background jobs?", ENTER),
        ("Which services run next to it?", ENTER),
        ("Write the project?", ""),
    ];
    for (last, (question, _)) in questions.iter().enumerate() {
        let space = space();
        let mut session = start(&space, &["new"]);
        answer(&mut session, &questions[..last]);
        session.wait_for_question(question);
        assert!(!session.is_in_normal_mode());
        session.send(CTRL_C);
        assert_eq!(session.wait(), Some(130), "{question}");
        assert!(session.is_in_normal_mode(), "{question}");
        assert!(is_empty(&space), "{question}");
        assert!(session.screen().contains("Nothing was written"));
    }
}

#[test]
fn a_signal_at_a_question_gives_the_terminal_back() {
    let space = space();
    let session = &mut start(&space, &["new"]);
    session.wait_for_question("What is the project called?");
    session.signal(Signal::TERM);
    assert_eq!(session.wait(), Some(130));
    assert!(session.is_in_normal_mode());
}

/// Scenario: answers-file: No short name can be derived
#[test]
fn a_name_without_latin_letters_needs_a_short_name() {
    let space = space();
    let mut session = start(&space, &["new", "shop"]);
    answer(&mut session, &[("What is the project called?", "订单\r")]);
    session.wait_for_question("Which short name do packages and paths use?");
    session.send("Not Valid\r");
    session.wait_for("! This cannot be used");
    session.send("\x15orders\r");
    session.wait_for_question("Which license?");

    let output = run(&space, &["new", "订单", "--default"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("`project.slug`"));
    assert!(is_empty(&space));
}

#[test]
fn a_directory_that_cannot_be_used_is_refused_at_the_question() {
    let space = space();
    fs::create_dir(space.path().join("full")).expect("created");
    fs::write(space.path().join("full/notes.txt"), "mine").expect("written");
    let mut session = start(&space, &["new"]);
    answer(
        &mut session,
        &[
            ("What is the project called?", "Order Desk\r"),
            ("In which directory?", "full\r"),
        ],
    );
    session.wait_for("notes.txt");
    session.send("\x15other\r");
    session.wait_for_question("Which license?");
}
