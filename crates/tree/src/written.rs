//! How a path of this system is written for people.

use std::borrow::Cow;
use std::path::Path;

/// The path as a message writes it. On Windows the full path of a file that
/// exists starts with `\\?\`, which no message keeps.
#[must_use]
pub fn written(path: &Path) -> String {
    let path = path.display().to_string();
    if cfg!(windows) {
        without_verbatim(&path).into_owned()
    } else {
        path
    }
}

/// A Windows path that starts with `\\?\`, typed with either separator, in the
/// form that says the same without it. Every other path stays as it is.
#[must_use]
pub fn without_verbatim(path: &str) -> Cow<'_, str> {
    let is_separator = |byte: &u8| matches!(byte, b'\\' | b'/');
    let has_prefix = matches!(path.as_bytes(), [a, b, b'?', d, ..]
        if is_separator(a) && is_separator(b) && is_separator(d));
    if !has_prefix {
        return Cow::Borrowed(path);
    }
    let path = path.replace('/', "\\");
    let rest = &path[4..];
    let share = rest
        .get(..4)
        .filter(|start| start.eq_ignore_ascii_case(r"UNC\"));
    Cow::Owned(match rest.as_bytes() {
        _ if share.is_some() => format!(r"\\{}", &rest[4..]),
        [drive, b':', ..] if drive.is_ascii_alphabetic() => rest.to_owned(),
        // A volume without a letter, for example: the form for devices.
        _ => format!(r"\\.\{rest}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(path: &str) -> String {
        without_verbatim(path).into_owned()
    }

    /// Scenario: generation-safety: Paths of a new project
    #[test]
    fn a_path_on_a_drive_starts_with_the_drive() {
        assert_eq!(said(r"\\?\C:\work\demo"), r"C:\work\demo");
        assert_eq!(said(r"\\?\d:\"), r"d:\");
        assert_eq!(said("//?/C:/work/demo"), r"C:\work\demo");
    }

    /// Scenario: generation-safety: Directory on a share
    #[test]
    fn a_path_on_a_share_starts_with_the_server() {
        assert_eq!(said(r"\\?\UNC\server\share\demo"), r"\\server\share\demo");
        assert_eq!(said(r"\\?\unc\server\share"), r"\\server\share");
    }

    /// Scenario: generation-safety: Long path
    #[test]
    fn a_long_path_loses_only_the_prefix() {
        let long = format!(r"C:\{}", vec!["a-long-name"; 40].join("\\"));
        assert!(long.len() > 260);
        assert_eq!(said(&format!(r"\\?\{long}")), long);
    }

    #[test]
    fn a_volume_is_named_as_a_device() {
        assert_eq!(said(r"\\?\Volume{1234}\demo"), r"\\.\Volume{1234}\demo");
    }

    #[test]
    fn a_path_without_the_prefix_stays_as_it_is() {
        for path in [
            r"C:\demo",
            r"\\server\share",
            r"\\.\pipe\x",
            "a/b",
            "/tmp/x",
            "",
        ] {
            assert_eq!(said(path), path);
        }
    }
}
