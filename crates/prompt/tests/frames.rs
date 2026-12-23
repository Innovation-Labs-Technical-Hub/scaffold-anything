//! What questions look like in terminals of any size, and what keys do.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use scaffold_prompt::{Choose, Frame, Hints, Item, Prompt, Reply, Step, Typed};
use unicode_width::UnicodeWidthStr as _;

fn hints() -> Hints {
    Hints {
        one: "Arrows or typing to choose, Enter to accept.".to_owned(),
        several: "Space to check, Enter to accept.".to_owned(),
        typed: "Enter to accept.".to_owned(),
        back: "Esc to go back.".to_owned(),
        default: "(default)".to_owned(),
    }
}

fn items(count: usize) -> Vec<Item> {
    (0..count)
        .map(|index| Item {
            label: format!("Option {index} with a rather long name"),
            reason: format!("Reason {index}, which takes more than one line when it is narrow."),
        })
        .collect()
}

fn press<P: Prompt>(prompt: &mut P, codes: &[KeyCode]) -> Step<P::Answer> {
    let mut step = Step::Open;
    for code in codes {
        step = prompt.key(KeyEvent::new(*code, KeyModifiers::NONE));
    }
    step
}

fn typed(text: &str) -> Vec<KeyCode> {
    text.chars().map(KeyCode::Char).collect()
}

fn text(frame: &Frame) -> String {
    let rows: Vec<&str> = frame.rows.iter().map(|row| row.text.as_str()).collect();
    rows.join("\n")
}

#[test]
fn a_list_fits_every_terminal_and_shows_the_highlighted_option() {
    for columns in 20..100 {
        for height in 12..40 {
            for active in [0, 7, 19] {
                let list = Choose::one("Which one?", items(20), active, Some(0)).with_back(true);
                let frame = list.frame(&hints(), columns, height);
                assert!(frame.rows.len() <= height, "{columns}x{height}");
                for row in &frame.rows {
                    assert!(row.text.width() <= columns, "{columns}: `{}`", row.text);
                }
                let marked = format!("> Option {active}");
                assert!(text(&frame).contains(&marked), "{columns}x{height}");
            }
        }
    }
}

#[test]
fn a_text_and_its_cursor_fit_every_terminal() {
    for columns in 10..60 {
        for text in [
            "",
            "short",
            "Đơn hàng Việt",
            "订单系统订单系统订单系统订单系统",
            &"x".repeat(80),
        ] {
            let mut prompt = Typed::new("What is it called?", text, |_| Ok(()));
            press(&mut prompt, &[KeyCode::End]);
            let frame = prompt.frame(&hints(), columns, 40);
            for row in &frame.rows {
                assert!(row.text.width() <= columns, "{columns}: `{}`", row.text);
            }
            let (row, column) = frame.cursor.expect("a cursor");
            assert!(
                row < frame.rows.len() && column < columns,
                "{columns} {text}"
            );
        }
    }
}

#[test]
fn arrows_go_around_the_list() {
    let mut list = Choose::one("Which one?", items(3), 0, None);
    let step = press(&mut list, &[KeyCode::Up, KeyCode::Enter]);
    assert_eq!(step, Step::Done(Reply::Answer(vec![2])));
    let step = press(&mut list, &[KeyCode::Down, KeyCode::Down, KeyCode::Enter]);
    assert_eq!(step, Step::Done(Reply::Answer(vec![1])));
}

#[test]
fn space_checks_and_unchecks() {
    let mut list = Choose::several("Which ones?", items(3), vec![true, false, false]);
    let keys = [
        KeyCode::Char(' '),
        KeyCode::Down,
        KeyCode::Char(' '),
        KeyCode::Enter,
    ];
    assert_eq!(press(&mut list, &keys), Step::Done(Reply::Answer(vec![1])));
    let shown = text(&list.frame(&hints(), 80, 24));
    assert!(shown.contains("> [x] Option 1"), "{shown}");
    assert!(shown.contains("  [ ] Option 0"), "{shown}");
}

#[test]
fn typing_that_matches_nothing_starts_again_with_the_last_letter() {
    let labels = ["Alpha", "Beta", "Gamma ray"];
    let items = labels.map(|label| Item {
        label: label.to_owned(),
        reason: String::new(),
    });
    let mut list = Choose::one("Which one?", items.to_vec(), 0, None);
    for (keys, expected) in [("be", 1), ("ray", 2), ("a", 0), ("zzz", 0)] {
        press(&mut list, &[KeyCode::Home]);
        press(&mut list, &typed(keys));
        let step = press(&mut list, &[KeyCode::Enter]);
        assert_eq!(step, Step::Done(Reply::Answer(vec![expected])), "{keys}");
    }
}

#[test]
fn typing_replaces_a_suggestion_and_edits_everything_else() {
    let answer = |keys: &[KeyCode]| {
        let mut prompt = Typed::new("Name?", "demo", |_| Ok(()));
        press(&mut prompt, keys);
        press(&mut prompt, &[KeyCode::Enter])
    };
    let is = |text: &str| Step::Done(Reply::Answer(text.to_owned()));
    assert_eq!(answer(&[]), is("demo"));
    assert_eq!(answer(&typed("shop")), is("shop"));
    assert_eq!(
        answer(&[KeyCode::Backspace, KeyCode::Char('i')]),
        is("demi")
    );
    assert_eq!(answer(&[KeyCode::Left, KeyCode::Char('x')]), is("demxo"));
}

#[test]
fn a_text_that_cannot_be_used_is_explained_and_stays() {
    let mut prompt = Typed::new("Name?", "", |text| {
        if text.is_empty() {
            Err("It is empty.".to_owned())
        } else {
            Ok(())
        }
    });
    assert_eq!(press(&mut prompt, &[KeyCode::Enter]), Step::Open);
    assert!(text(&prompt.frame(&hints(), 40, 10)).contains("! It is empty."));
    prompt.paste("pas\u{1b}ted\nline");
    assert_eq!(
        press(&mut prompt, &[KeyCode::Enter]),
        Step::Done(Reply::Answer("pastedline".to_owned()))
    );
}
