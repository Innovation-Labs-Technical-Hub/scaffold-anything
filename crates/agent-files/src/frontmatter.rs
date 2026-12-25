//! The part of a `SKILL.md` front matter that every agent requires.
//!
//! Only top-level `key: value` pairs are read, including folded (`>`) and
//! literal (`|`) blocks. Other keys are kept in the file and ignored here.

/// The `name` and `description` of a skill, when present.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Frontmatter {
    pub(crate) name: Option<String>,
    pub(crate) description: Option<String>,
}

/// Reads the front matter at the start of `text`. An error reads after the path
/// of the file.
pub(crate) fn parse(text: &str) -> Result<Frontmatter, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Err("must start with a `---` front matter line".into());
    }
    let mut body = Vec::new();
    let mut closed = false;
    for line in lines {
        if line.trim_end() == "---" {
            closed = true;
            break;
        }
        body.push(line);
    }
    if !closed {
        return Err("its front matter has no closing `---` line".into());
    }

    let mut front = Frontmatter::default();
    let mut index = 0;
    while index < body.len() {
        let line = body[index];
        index += 1;
        if line.starts_with([' ', '\t', '#']) || line.trim().is_empty() {
            continue;
        }
        let Some((key, raw)) = line.split_once(':') else {
            continue;
        };
        let raw = raw.trim();
        let value = if raw.starts_with(['>', '|']) {
            let folded = raw.starts_with('>');
            let mut parts = Vec::new();
            while index < body.len()
                && (body[index].starts_with([' ', '\t']) || body[index].trim().is_empty())
            {
                parts.push(body[index].trim());
                index += 1;
            }
            parts
                .join(if folded { " " } else { "\n" })
                .trim()
                .to_owned()
        } else {
            unquote(raw).to_owned()
        };
        match key.trim() {
            "name" => front.name = Some(value),
            "description" => front.description = Some(value),
            _ => {}
        }
    }
    Ok(front)
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_plain_and_quoted_values() {
        let front = parse("---\nname: review\ndescription: \"Reviews a change\"\n---\nBody\n")
            .expect("valid front matter");
        assert_eq!(front.name.as_deref(), Some("review"));
        assert_eq!(front.description.as_deref(), Some("Reviews a change"));
    }

    #[test]
    fn reads_folded_blocks_and_ignores_other_keys() {
        let text = "---\nname: spec\ndescription: >\n  Writes a spec\n  before code.\nallowed-tools:\n  - Read\n---\n";
        let front = parse(text).expect("valid front matter");
        assert_eq!(
            front.description.as_deref(),
            Some("Writes a spec before code.")
        );
        assert_eq!(front.name.as_deref(), Some("spec"));
    }

    #[test]
    fn refuses_a_file_without_front_matter() {
        assert!(parse("# Title\n").is_err());
    }

    #[test]
    fn refuses_unclosed_front_matter() {
        assert!(parse("---\nname: x\n").is_err());
    }
}
