//! Fitting text into a number of columns.

use unicode_width::{UnicodeWidthChar as _, UnicodeWidthStr as _};

/// The columns a text takes.
pub(crate) fn width(text: &str) -> usize {
    text.width()
}

/// Breaks a text between words, and inside a word that is longer than a line.
pub(crate) fn words(text: &str, columns: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && width(&line) + 1 + width(word) <= columns {
            line.push(' ');
            line.push_str(word);
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        let mut pieces = characters(word, columns);
        line = pieces.pop().unwrap_or_default();
        lines.extend(pieces);
    }
    lines.push(line);
    lines
}

/// Breaks a text at the column, wherever that is. Always at least one line.
pub(crate) fn characters(text: &str, columns: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut used = 0;
    for c in text.chars() {
        let wide = c.width().unwrap_or(0);
        if used + wide > columns && used > 0 {
            lines.push(String::new());
            used = 0;
        }
        if let Some(line) = lines.last_mut() {
            line.push(c);
        }
        used += wide;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_between_words_and_inside_long_ones() {
        assert_eq!(words("one two three", 7), ["one two", "three"]);
        assert_eq!(words("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
        assert_eq!(words("", 3), [""]);
    }

    #[test]
    fn counts_columns_not_letters() {
        assert_eq!(characters("订单系统", 5), ["订单", "系统"]);
        // A mark on its own takes no column.
        assert_eq!(characters("e\u{301}e\u{301}", 2), ["e\u{301}e\u{301}"]);
    }
}
