//! Reads the versions a module file declares.

use serde_json::Value;

/// One version a file declares, with its catalog id.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Declared {
    pub(crate) id: String,
    pub(crate) version: String,
}

/// Dependency manifests of ecosystems that have no reader yet. Their modules
/// bring one.
const UNREADABLE: &[&str] = &[
    "Cargo.toml",
    "Gemfile",
    "Package.swift",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "libs.versions.toml",
    "pom.xml",
    "pubspec.yaml",
    "pyproject.toml",
    "requirements.txt",
];

/// Reads `text`, the content of a file named `name`.
pub(crate) fn read(name: &str, text: &str) -> Result<Vec<Declared>, String> {
    if UNREADABLE.contains(&name) {
        return Err("declares versions in a format the version check cannot read yet".to_owned());
    }
    let extension = name.rsplit('.').next().unwrap_or_default();
    if name == "package.json" {
        package_json(text)
    } else if name == "mise.toml" {
        mise_toml(text)
    } else if name == "go.mod" {
        go_mod(text)
    } else if name.starts_with("Dockerfile") || extension == "Dockerfile" {
        Ok(dockerfile(text))
    } else if matches!(extension, "yaml" | "yml") {
        Ok(yaml(text))
    } else {
        Ok(Vec::new())
    }
}

fn declared(id: String, version: &str) -> Declared {
    Declared {
        id,
        version: version.to_owned(),
    }
}

fn package_json(text: &str) -> Result<Vec<Declared>, String> {
    let json: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut found = Vec::new();
    for group in [
        "dependencies",
        "devDependencies",
        "optionalDependencies",
        "peerDependencies",
    ] {
        let Some(group) = json.get(group).and_then(Value::as_object) else {
            continue;
        };
        for (name, version) in group {
            let version = version.as_str().unwrap_or_default();
            // A package of the same workspace has no version of its own.
            if version != "workspace:*" {
                found.push(declared(format!("npm:{name}"), version));
            }
        }
    }
    if let Some(overrides) = json.get("overrides").and_then(Value::as_object) {
        overridden(overrides, &mut found);
    }
    if let Some(manager) = json.get("packageManager").and_then(Value::as_str) {
        let (name, version) = manager.split_once('@').unwrap_or((manager, ""));
        found.push(declared(format!("tool:{name}"), version));
    }
    Ok(found)
}

/// npm nests an override under the package whose dependency it replaces.
fn overridden(overrides: &serde_json::Map<String, Value>, found: &mut Vec<Declared>) {
    for (name, version) in overrides {
        match version {
            Value::Object(inner) => overridden(inner, found),
            // `$name` repeats the version the file declares for that package.
            Value::String(version) if version.starts_with('$') => {}
            version => found.push(declared(
                format!("npm:{name}"),
                version.as_str().unwrap_or_default(),
            )),
        }
    }
}

fn mise_toml(text: &str) -> Result<Vec<Declared>, String> {
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let Some(tools) = table.get("tools").and_then(toml::Value::as_table) else {
        return Ok(Vec::new());
    };
    Ok(tools
        .iter()
        .map(|(name, value)| {
            let version = value
                .as_str()
                .or_else(|| value.get("version").and_then(toml::Value::as_str))
                .unwrap_or_default();
            let id = if name.starts_with("npm:") {
                name.clone()
            } else {
                format!("tool:{name}")
            };
            declared(id, version)
        })
        .collect())
}

/// What a Go module asks for itself. What only its dependencies need is marked
/// as indirect, and held by the sums next to it.
fn go_mod(text: &str) -> Result<Vec<Declared>, String> {
    Ok(go_requirements(text)?
        .into_iter()
        .filter(|(_, _, is_direct)| *is_direct)
        .map(|(name, version, _)| {
            let id = match name {
                "go" => "tool:go".to_owned(),
                name => format!("go:{name}"),
            };
            declared(id, version.trim_start_matches('v'))
        })
        .collect())
}

/// Every version in a `go.mod`, with whether the module asks for it itself. The
/// version of Go is there under the name `go`.
pub(crate) fn go_requirements(text: &str) -> Result<Vec<(&str, &str, bool)>, String> {
    let mut found = Vec::new();
    let mut is_block = false;
    for line in text.lines() {
        let (code, comment) = line.split_once("//").unwrap_or((line, ""));
        let mut words: Vec<&str> = code.split_whitespace().collect();
        if words.first() == Some(&"require") {
            words.remove(0);
            is_block = is_block || words == ["("];
        } else if !is_block {
            match words[..] {
                [] | ["module", _] => {}
                ["go", version] => found.push(("go", version, true)),
                [word, ..] => {
                    return Err(format!(
                        "has a `{word}`, which the version check cannot read yet"
                    ));
                }
            }
            continue;
        }
        match words[..] {
            [name, version] => found.push((name, version, comment.trim() != "indirect")),
            [")"] => is_block = false,
            _ => {}
        }
    }
    Ok(found)
}

fn dockerfile(text: &str) -> Vec<Declared> {
    let mut stages: Vec<&str> = vec!["scratch"];
    let mut found = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("from")) {
            continue;
        }
        let mut words = words.skip_while(|word| word.starts_with("--"));
        let image = words.next().unwrap_or_default();
        if !stages.contains(&image) {
            found.push(image_reference(image));
        }
        if words.next().is_some_and(|w| w.eq_ignore_ascii_case("as")) {
            stages.extend(words.next());
        }
    }
    found
}

fn yaml(text: &str) -> Vec<Declared> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_start().trim_start_matches("- ");
            if let Some(image) = line.strip_prefix("image:") {
                return Some(image_reference(value(image)));
            }
            // A tool that a workflow downloads itself.
            if let Some((name, version)) = line.split_once("_VERSION:") {
                let name = name.to_lowercase().replace('_', "-");
                return Some(declared(format!("tool:{name}"), value(version)));
            }
            let action = value(line.strip_prefix("uses:")?);
            // A path is an action of the same repository.
            (!action.starts_with('.')).then(|| {
                let (name, sha) = action.split_once('@').unwrap_or((action, ""));
                declared(format!("action:{name}"), sha)
            })
        })
        .collect()
}

/// A YAML value without its comment and quotes.
fn value(text: &str) -> &str {
    let text = text.split(" #").next().unwrap_or(text).trim();
    text.trim_matches(['"', '\''])
}

fn image_reference(image: &str) -> Declared {
    let before_digest = image.split('@').next().unwrap_or(image);
    // A colon before the last slash belongs to a registry's port.
    let name_start = before_digest.rfind('/').map_or(0, |slash| slash + 1);
    let end = before_digest[name_start..]
        .find(':')
        .map_or(before_digest.len(), |colon| name_start + colon);
    let version = image[end..].trim_start_matches(':');
    declared(format!("image:{}", &image[..end]), version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(name: &str, text: &str) -> Vec<(String, String)> {
        read(name, text)
            .expect("readable")
            .into_iter()
            .map(|d| (d.id, d.version))
            .collect()
    }

    fn pair(id: &str, version: &str) -> (String, String) {
        (id.to_owned(), version.to_owned())
    }

    #[test]
    fn reads_npm_and_mise_versions() {
        assert_eq!(
            pairs(
                "package.json",
                r#"{"packageManager":"bun@1.4.2","dependencies":{"hono":"^5.0.0","@demo/kernel":"workspace:*"}}"#
            ),
            [pair("npm:hono", "^5.0.0"), pair("tool:bun", "1.4.2")]
        );
        assert_eq!(
            pairs(
                "mise.toml",
                "[tools]\nnode = \"24.1.0\"\n\"npm:x\" = { version = \"latest\" }\n"
            ),
            [pair("tool:node", "24.1.0"), pair("npm:x", "latest")]
        );
    }

    #[test]
    fn reads_npm_overrides_at_any_depth() {
        assert_eq!(
            pairs(
                "package.json",
                r#"{"overrides":{"a":{"b":"1.0.0","c":{"d":"^2.0.0"}},"e":"$e"}}"#
            ),
            [pair("npm:b", "1.0.0"), pair("npm:d", "^2.0.0")]
        );
    }

    #[test]
    fn reads_go_modules() {
        let text = "module example.com/a\n\ngo 1.27.5\n\nrequire example.com/one v1.2.3\n\nrequire (\n\texample.com/two/v2 v2.0.0 // kept for a reason\n\texample.com/three v0.1.0 // indirect\n)\n";
        assert_eq!(
            pairs("go.mod", text),
            [
                pair("tool:go", "1.27.5"),
                pair("go:example.com/one", "1.2.3"),
                pair("go:example.com/two/v2", "2.0.0")
            ]
        );
        for hidden in [
            "replace example.com/one => example.com/other v1.2.4",
            "toolchain go1.27.9",
        ] {
            let refused = read("go.mod", &format!("{text}\n{hidden}\n"));
            assert!(refused.is_err(), "{hidden}");
        }
    }

    #[test]
    fn reads_images_and_actions() {
        assert_eq!(
            pairs(
                "Dockerfile",
                "FROM --platform=linux/amd64 registry:5000/node:24@sha256:ab AS build\nFROM build\nFROM scratch\n"
            ),
            [pair("image:registry:5000/node", "24@sha256:ab")]
        );
        assert_eq!(
            pairs(
                "ci.yml",
                "- uses: actions/checkout@v6 # note\n- uses: ./local\n  image: \"postgres\"\nenv:\n  SOME_TOOL_VERSION: \"1.2.3\"\n"
            ),
            [
                pair("action:actions/checkout", "v6"),
                pair("image:postgres", ""),
                pair("tool:some-tool", "1.2.3")
            ]
        );
    }
}
