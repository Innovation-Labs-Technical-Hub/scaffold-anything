use std::collections::BTreeMap;

/// Texts by id. Ids are the dotted path of keys in a TOML file.
#[derive(Debug, Clone, Default)]
pub struct Messages(BTreeMap<String, String>);

impl Messages {
    /// Reads texts from TOML.
    ///
    /// # Errors
    ///
    /// Fails when the text is not TOML or holds something other than texts.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let mut messages = BTreeMap::new();
        flatten("", table, &mut messages)?;
        Ok(Self(messages))
    }

    /// The text with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&str> {
        self.0.get(id).map(String::as_str)
    }

    /// The text with this id, with `{name}` replaced by each given value. A
    /// missing id gives the id itself, so nothing is hidden from the user.
    #[must_use]
    pub fn fill(&self, id: &str, values: &[(&str, &str)]) -> String {
        let mut rest = self.get(id).unwrap_or(id);
        let mut text = String::with_capacity(rest.len());
        // One pass, so that a value that looks like `{name}` stays a value.
        while let Some(start) = rest.find('{') {
            text.push_str(&rest[..start]);
            rest = &rest[start..];
            let found = values.iter().find_map(|(name, value)| {
                let after = rest.strip_prefix('{')?.strip_prefix(name)?;
                Some((value, after.strip_prefix('}')?))
            });
            if let Some((value, after)) = found {
                text.push_str(value);
                rest = after;
            } else {
                text.push('{');
                rest = &rest[1..];
            }
        }
        text + rest
    }

    /// Every id, in order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

fn flatten(
    parent: &str,
    table: toml::Table,
    messages: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    for (key, value) in table {
        let id = if parent.is_empty() {
            key
        } else {
            format!("{parent}.{key}")
        };
        match value {
            toml::Value::String(text) => {
                messages.insert(id, text);
            }
            toml::Value::Table(table) => flatten(&id, table, messages)?,
            _ => return Err(format!("`{id}` is not a text")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_values_once_and_leaves_unknown_braces() {
        let messages = Messages::parse("[a]\nb = \"{x} and {y} {z}\"\n").expect("valid");
        assert_eq!(
            messages.fill("a.b", &[("x", "{y}"), ("y", "2")]),
            "{y} and 2 {z}"
        );
        assert_eq!(messages.fill("a.missing", &[]), "a.missing");
    }
}
