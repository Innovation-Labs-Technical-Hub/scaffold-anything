use std::fmt;

use scaffold_tree::{NameProblem, check_name};

use crate::letters::{is_combining_mark, plain};

const NAME_MAX_CHARS: usize = 100;
const SLUG_MAX_CHARS: usize = 50;

/// Why a name cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// The text is empty.
    Empty,
    /// The text is longer than the limit given.
    TooLong(usize),
    /// The text has a line break, a control character or an invisible one.
    NotPrintable,
    /// No short name can be derived from the text.
    NoSlug,
    /// The short name has a wrong form.
    SlugForm,
    /// Windows reserves the short name.
    Reserved,
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "it is empty"),
            Self::TooLong(max) => write!(f, "it is longer than {max} characters"),
            Self::NotPrintable => write!(
                f,
                "it has a line break, a control character or an invisible character"
            ),
            Self::NoSlug => write!(f, "no short name can be derived from it"),
            Self::SlugForm => write!(
                f,
                "a short name is lowercase letters, digits and single hyphens, and starts with a letter"
            ),
            Self::Reserved => write!(f, "Windows reserves this name"),
        }
    }
}

impl std::error::Error for NameError {}

/// Checks a text that is written into documents as it is: a project name or a
/// copyright holder.
///
/// # Errors
///
/// Refuses anything but one line of printable text of limited length.
pub fn check_line(text: &str) -> Result<(), NameError> {
    if text.trim().is_empty() {
        return Err(NameError::Empty);
    }
    if text.chars().any(is_unprintable) {
        return Err(NameError::NotPrintable);
    }
    if text.chars().count() > NAME_MAX_CHARS {
        return Err(NameError::TooLong(NAME_MAX_CHARS));
    }
    Ok(())
}

fn is_unprintable(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
        )
}

/// A short name used in packages and paths: lowercase ASCII letters, digits
/// and single hyphens, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slug(String);

impl Slug {
    /// Checks and takes a short name.
    ///
    /// # Errors
    ///
    /// Fails when the form is wrong, or Windows reserves the name.
    pub fn new(text: &str) -> Result<Self, NameError> {
        if text.is_empty() {
            return Err(NameError::Empty);
        }
        if text.len() > SLUG_MAX_CHARS {
            return Err(NameError::TooLong(SLUG_MAX_CHARS));
        }
        let letters = text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        let starts = text.starts_with(|c: char| c.is_ascii_lowercase());
        if !letters || !starts || text.ends_with('-') || text.contains("--") {
            return Err(NameError::SlugForm);
        }
        match check_name(text) {
            Err(NameProblem::Reserved) => Err(NameError::Reserved),
            Err(_) => Err(NameError::SlugForm),
            Ok(()) => Ok(Self(text.to_owned())),
        }
    }

    /// Derives a short name from a project name.
    ///
    /// # Errors
    ///
    /// Fails when the name has no usable letter, starts with a digit, or
    /// gives a name Windows reserves.
    pub fn derive(name: &str) -> Result<Self, NameError> {
        let mut text = String::new();
        for c in name.chars().flat_map(char::to_lowercase) {
            if c.is_ascii_alphanumeric() {
                text.push(c);
            } else if let Some(letters) = plain(c) {
                text.push_str(letters);
            } else if !is_combining_mark(c) && !matches!(c, '\'' | '\u{2019}') {
                // Everything else separates words.
                if !text.is_empty() && !text.ends_with('-') {
                    text.push('-');
                }
            }
        }
        text.truncate(SLUG_MAX_CHARS);
        let text = text.trim_end_matches('-');
        match Self::new(text) {
            Err(NameError::Reserved) => Err(NameError::Reserved),
            Err(_) => Err(NameError::NoSlug),
            Ok(slug) => Ok(slug),
        }
    }

    /// The short name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The words of the short name.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.0.split('-')
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn derived(name: &str) -> Result<String, NameError> {
        Slug::derive(name).map(|slug| slug.to_string())
    }

    #[test]
    fn derives_short_names_from_vietnamese_in_both_unicode_forms() {
        assert_eq!(derived("Đơn hàng Việt"), Ok("don-hang-viet".to_owned()));
        // The same letters written with separate marks.
        let decomposed = "\u{110}o\u{31b}n ha\u{300}ng Vie\u{323}\u{302}t";
        assert_eq!(derived(decomposed), Ok("don-hang-viet".to_owned()));
        assert_eq!(
            derived("Quản lý kho & bán lẻ"),
            Ok("quan-ly-kho-ban-le".to_owned())
        );
    }

    #[test]
    fn derives_short_names_from_other_spellings() {
        assert_eq!(derived("Order Desk"), Ok("order-desk".to_owned()));
        assert_eq!(derived("  Bob's_Shop!  "), Ok("bobs-shop".to_owned()));
        assert_eq!(derived("Straße Øst"), Ok("strasse-ost".to_owned()));
        assert_eq!(derived(&"long name ".repeat(9)).map(|s| s.len()), Ok(49));
    }

    #[test]
    fn says_when_no_short_name_fits() {
        assert_eq!(derived("订单"), Err(NameError::NoSlug));
        assert_eq!(derived("3D shop"), Err(NameError::NoSlug));
        assert_eq!(derived("Nul"), Err(NameError::Reserved));
        assert_eq!(derived("COM1"), Err(NameError::Reserved));
    }

    #[test]
    fn refuses_text_that_would_break_a_file() {
        assert_eq!(check_line("Đơn hàng \"Việt\""), Ok(()));
        for text in ["a\nb", "a\u{1b}[31mb", "a\u{202e}b", "a\u{2028}b"] {
            assert_eq!(check_line(text), Err(NameError::NotPrintable));
        }
        assert_eq!(check_line("  "), Err(NameError::Empty));
        assert_eq!(check_line(&"a".repeat(101)), Err(NameError::TooLong(100)));
    }

    #[test]
    fn refuses_short_names_of_the_wrong_form() {
        for text in ["Order", "order_desk", "-a", "a-", "a--b", "1a", "a/b", ".."] {
            assert_eq!(Slug::new(text), Err(NameError::SlugForm), "{text}");
        }
        assert_eq!(Slug::new("aux"), Err(NameError::Reserved));
    }
}
