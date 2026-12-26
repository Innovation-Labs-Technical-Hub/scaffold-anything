//! The elements of a built page with their attributes. It reads what the site
//! builder writes, not any HTML there could be.

/// One start tag.
#[derive(Debug, PartialEq, Eq)]
pub struct Element {
    /// Its name, in lower case.
    pub name: String,
    attributes: Vec<(String, String)>,
    /// What a `style` element holds; empty for every other element.
    pub style: String,
}

impl Element {
    /// The value of this attribute, with its character references read.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Every start tag of `page`, without those in comments, scripts and styles.
pub fn elements(page: &str) -> Vec<Element> {
    let mut found = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let (mut element, after) = element(rest);
        rest = after;
        // What is inside is code, not markup.
        if element.name == "script" || element.name == "style" {
            let end = format!("</{}", element.name);
            let (inside, after) = rest.split_at(rest.find(&end).unwrap_or(rest.len()));
            if element.name == "style" {
                inside.clone_into(&mut element.style);
            }
            rest = after;
        }
        found.push(element);
    }
    found
}

/// The tag that starts `text`, which is past its `<`, and what follows it.
fn element(text: &str) -> (Element, &str) {
    let ends_name = |c: char| c.is_ascii_whitespace() || c == '/' || c == '>';
    let end = text.find(ends_name).unwrap_or(text.len());
    let name = text[..end].to_ascii_lowercase();
    let mut rest = &text[end..];
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '/');
        if rest.is_empty() || rest.starts_with('>') {
            break;
        }
        let end = rest
            .find(|c: char| c == '=' || ends_name(c))
            .unwrap_or(rest.len())
            .max(1);
        let attribute = rest[..end].to_ascii_lowercase();
        rest = rest[end..].trim_start();
        let mut value = "";
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            let quoted = after.chars().next().filter(|c| matches!(c, '"' | '\''));
            (value, rest) = if let Some(quote) = quoted {
                after[1..].split_once(quote).unwrap_or((&after[1..], ""))
            } else {
                let end = after
                    .find(|c: char| c.is_ascii_whitespace() || c == '>')
                    .unwrap_or(after.len());
                after.split_at(end)
            };
        }
        attributes.push((attribute, decoded(value)));
    }
    let rest = rest.strip_prefix('>').unwrap_or(rest);
    let element = Element {
        name,
        attributes,
        style: String::new(),
    };
    (element, rest)
}

/// The character references an address can hold.
fn decoded(value: &str) -> String {
    let mut value = value.to_owned();
    // `&amp;` last, so that what it gives is not read a second time.
    for (reference, character) in [
        ("&quot;", "\""),
        ("&#34;", "\""),
        ("&#x27;", "'"),
        ("&#39;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&#38;", "&"),
        ("&amp;", "&"),
    ] {
        value = value.replace(reference, character);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_attributes_however_they_are_written() {
        let found = elements("<A Href=x data-a='1 > 0' hidden src=\"a&amp;lt;\">t</a><br/>");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "a");
        assert_eq!(found[0].get("href"), Some("x"));
        assert_eq!(found[0].get("data-a"), Some("1 > 0"));
        assert_eq!(found[0].get("hidden"), Some(""));
        assert_eq!(found[0].get("src"), Some("a&lt;"));
        assert_eq!(found[1].name, "br");
    }
}
