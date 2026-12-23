//! Rules for one file or directory name that every platform can store.

use std::fmt;

/// Names Windows keeps for devices, with any extension.
const RESERVED: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$"];
const RESERVED_NUMBERED: &[&str] = &["com", "lpt"];
const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const MAX_BYTES: usize = 255;

/// Why a name cannot be stored on every platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameProblem {
    /// The name is empty.
    Empty,
    /// The name is `.` or `..`.
    Relative,
    /// The name holds a character Windows forbids, or a control character.
    Character(char),
    /// Windows drops a space or dot at the end of a name.
    TrailingSpaceOrDot,
    /// Windows keeps the name for a device.
    Reserved,
    /// The name is longer than file systems store.
    TooLong,
}

impl fmt::Display for NameProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "it is empty"),
            Self::Relative => write!(f, "it is a relative step, not a name"),
            Self::Character(c) if c.is_control() => write!(f, "it holds a control character"),
            Self::Character(c) => write!(f, "it holds `{c}`, which Windows does not allow"),
            Self::TrailingSpaceOrDot => {
                write!(f, "it ends with a space or a dot, which Windows drops")
            }
            Self::Reserved => write!(f, "Windows reserves this name"),
            Self::TooLong => write!(f, "it is longer than {MAX_BYTES} bytes"),
        }
    }
}

/// Checks one file or directory name.
///
/// # Errors
///
/// Returns the first reason the name cannot be stored on Linux, macOS and
/// Windows alike.
pub fn check_name(name: &str) -> Result<(), NameProblem> {
    if name.is_empty() {
        return Err(NameProblem::Empty);
    }
    if name == "." || name == ".." {
        return Err(NameProblem::Relative);
    }
    if let Some(bad) = name
        .chars()
        .find(|c| c.is_control() || FORBIDDEN.contains(c))
    {
        return Err(NameProblem::Character(bad));
    }
    if name.ends_with([' ', '.']) {
        return Err(NameProblem::TrailingSpaceOrDot);
    }
    if is_reserved(name) {
        return Err(NameProblem::Reserved);
    }
    if name.len() > MAX_BYTES {
        return Err(NameProblem::TooLong);
    }
    Ok(())
}

fn is_reserved(name: &str) -> bool {
    // `nul.txt` and `nul .txt` are the device as well.
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim_end()
        .to_ascii_lowercase();
    if RESERVED.contains(&stem.as_str()) {
        return true;
    }
    RESERVED_NUMBERED.iter().any(|device| {
        stem.strip_prefix(device).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None)
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ordinary_names_in_any_script() {
        for name in ["README.md", ".gitignore", "đơn hàng", "console", "com10"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn refuses_device_names_in_any_case_and_with_any_extension() {
        for name in [
            "con",
            "NUL",
            "Aux.txt",
            "nul.tar.gz",
            "com1",
            "LPT9.log",
            "com\u{b9}",
            "nul .txt",
        ] {
            assert_eq!(check_name(name), Err(NameProblem::Reserved), "{name}");
        }
    }

    #[test]
    fn refuses_what_windows_cannot_store() {
        assert_eq!(check_name("a:b"), Err(NameProblem::Character(':')));
        assert_eq!(check_name("a\nb"), Err(NameProblem::Character('\n')));
        assert_eq!(check_name("name."), Err(NameProblem::TrailingSpaceOrDot));
        assert_eq!(check_name("name "), Err(NameProblem::TrailingSpaceOrDot));
        assert_eq!(check_name(".."), Err(NameProblem::Relative));
        assert_eq!(check_name(""), Err(NameProblem::Empty));
        assert_eq!(check_name(&"a".repeat(256)), Err(NameProblem::TooLong));
    }
}
