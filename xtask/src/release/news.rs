//! What the page of one release says is new for a user. The text belongs to one
//! version, so the page of any other version does not repeat it.

/// The version the text is about.
const VERSION: &str = "0.0.4";

const NEWS: &str = "\
- The mobile app and the desktop app are offered, alone or together, each with the back end and the
  web app. Releases 0.0.1 to 0.0.3 refused them.
- In the mobile app, a sign-in stays in the app and opens no browser.
- The mobile app says that the service does not answer when a sign-in gets no answer. Its tests show
  this; it was not seen on an emulator or a phone.
";

/// The part of the page of the release of `version` about what is new, which
/// is empty for a version without a text.
pub fn part(version: &str) -> String {
    if version != VERSION {
        return String::new();
    }
    format!("## New in {VERSION}\n\n{NEWS}\n")
}

#[cfg(test)]
mod tests {
    use crate::release::page;

    #[test]
    fn the_page_of_the_release_says_what_is_new() {
        let page = page::notes("0.0.4").expect("the built-in catalog");
        let page = page.replace("\n  ", " ");
        for said in [
            "## New in 0.0.4",
            "The mobile app and the desktop app are offered",
            "a sign-in stays in the app and opens no browser.",
            "says that the service does not answer when a sign-in gets no answer.",
            "it was not seen on an emulator or a phone.",
            "## What was not tried with the apps",
        ] {
            assert!(page.contains(said), "no `{said}` in {page}");
        }
    }

    #[test]
    fn the_page_of_another_release_does_not_repeat_it() {
        let page = page::notes("0.0.5").expect("the built-in catalog");
        assert!(!page.contains("## New in"), "{page}");
    }
}
