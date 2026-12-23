//! Looks for newer versions of what the catalog pins. It writes only
//! `catalog/versions.toml`; the check of the catalog then names every module
//! that still has the old version.

use std::fs;
use std::path::Path;
use std::process::Command;

const CATALOG: &str = "catalog/versions.toml";

/// A version of three numbers.
type Numbers = (u64, u64, u64);

/// Every published version of a pin, or `None` when nobody can be asked.
type Published<'a> = &'a dyn Fn(&str) -> Result<Option<Vec<String>>, String>;

/// What is newer than the pinned version.
#[derive(Debug, Default, PartialEq, Eq)]
struct Newer {
    /// The newest version with the same major number.
    compatible: Option<String>,
    /// The newest version, when its major number is higher.
    major: Option<String>,
}

pub fn run(root: &Path, with_major: bool) -> Result<(), String> {
    let file = root.join(CATALOG);
    let text = fs::read_to_string(&file).map_err(|error| format!("{CATALOG}: {error}"))?;
    let changed = propose(&text, with_major, &published)?;
    if changed == text {
        println!("{CATALOG} is unchanged.");
        return Ok(());
    }
    fs::write(&file, changed).map_err(|error| format!("{CATALOG}: {error}"))?;
    println!("{CATALOG} has the new versions. `cargo xtask catalog` names the modules to change.");
    Ok(())
}

/// The text of the catalog with newer versions, and nothing else changed.
fn propose(text: &str, with_major: bool, published: Published<'_>) -> Result<String, String> {
    let mut document: toml_edit::DocumentMut = text
        .parse()
        .map_err(|error| format!("{CATALOG}: {error}"))?;
    let pins = document
        .get_mut("version")
        .and_then(toml_edit::Item::as_array_of_tables_mut)
        .ok_or_else(|| format!("{CATALOG}: has no versions"))?;
    for pin in pins.iter_mut() {
        let read = |key: &str| {
            pin.get(key)
                .and_then(toml_edit::Item::as_str)
                .unwrap_or_default()
        };
        let (id, current) = (read("id").to_owned(), read("version").to_owned());
        if pin.contains_key("only_for") {
            println!("{id} {current}: kept as it is. {}", read("reason"));
            continue;
        }
        let Some(versions) = published(&id)? else {
            println!("{id} {current}: look for newer versions by hand");
            continue;
        };
        let newer = newer(&current, &versions);
        if let Some(major) = &newer.major
            && !with_major
        {
            println!("{id} {current}: {major} is a new major version; `--major` takes it");
        }
        let chosen = newer.major.filter(|_| with_major).or(newer.compatible);
        if let Some(chosen) = chosen {
            println!("{id} {current} -> {chosen}");
            // Assigning the value alone would drop the comments around it.
            if let Some(value) = pin
                .get_mut("version")
                .and_then(toml_edit::Item::as_value_mut)
            {
                let decor = value.decor().clone();
                *value = chosen.into();
                *value.decor_mut() = decor;
            }
        }
    }
    Ok(document.to_string())
}

fn newer(current: &str, published: &[String]) -> Newer {
    let Some(pinned) = numbers(current) else {
        return Newer::default();
    };
    let newest = |fits: &dyn Fn(Numbers) -> bool| {
        published
            .iter()
            .filter_map(|version| Some((numbers(version)?, version)))
            .filter(|(numbers, _)| *numbers > pinned && fits(*numbers))
            .max()
            .map(|(_, version)| version.clone())
    };
    Newer {
        compatible: newest(&|numbers| numbers.0 == pinned.0),
        major: newest(&|numbers| numbers.0 > pinned.0),
    }
}

/// The numbers of a released version; `None` for a prerelease.
fn numbers(version: &str) -> Option<Numbers> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let numbers = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(numbers)
}

/// Every published version, or `None` when nobody can be asked.
fn published(id: &str) -> Result<Option<Vec<String>>, String> {
    let output = |program: &str, arguments: &[&str]| {
        let output = Command::new(program).args(arguments).output();
        let output = output.map_err(|error| format!("could not start `{program}`: {error}"))?;
        if !output.status.success() {
            let reason = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(format!("{id}: `{program}` failed: {reason}"));
        }
        serde_json::from_slice::<serde_json::Value>(&output.stdout)
            .map_err(|error| format!("{id}: {error}"))
    };
    let texts = |value: &serde_json::Value| -> Vec<String> {
        let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
        match value {
            serde_json::Value::Array(values) => values.iter().filter_map(text).collect(),
            value => text(value).into_iter().collect(),
        }
    };
    if let Some(package) = id.strip_prefix("npm:") {
        let versions = output("npm", &["view", package, "versions", "--json"])?;
        return Ok(Some(texts(&versions)));
    }
    if id == "tool:node" {
        let index = "https://nodejs.org/dist/index.json";
        let releases = output("curl", &["--fail", "--silent", "--show-error", index])?;
        // Only lines with long-term support are for projects.
        let releases = releases.as_array().cloned().unwrap_or_default();
        let supported = releases.iter().filter(|release| release["lts"].is_string());
        let versions = supported.flat_map(|release| texts(&release["version"]));
        return Ok(Some(
            versions
                .map(|v| v.trim_start_matches('v').to_owned())
                .collect(),
        ));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "\
# Every version.
[licenses]
allow = [\"MIT\"]

[[version]]
id = \"npm:one\" # the first
version = \"1.4.0\" # pinned
license = \"MIT\"

[[version]]
id = \"image:two\"
version = \"18.1\"
license = \"MIT\"

[[version]]
id = \"npm:one\"
version = \"0.9.0\"
license = \"MIT\"
only_for = \"stack.old\"
reason = \"It is made for 0.9.\"
";

    fn propose_from(published: &[&str], with_major: bool) -> String {
        let versions: Vec<String> = published.iter().map(|v| (*v).to_owned()).collect();
        propose(TEXT, with_major, &|id| {
            Ok(id.starts_with("npm:").then(|| versions.clone()))
        })
        .expect("a catalog")
    }

    /// Scenario: catalog: Update proposed
    #[test]
    fn a_newer_version_replaces_the_pinned_one_and_nothing_else() {
        assert_eq!(
            propose_from(&["1.3.9", "1.4.0", "1.10.0", "1.9.2"], false),
            TEXT.replace("1.4.0", "1.10.0")
        );
        assert_eq!(propose_from(&["1.4.0", "1.3.0"], false), TEXT);
    }

    /// Scenario: catalog: Update of a version for one module
    #[test]
    fn a_version_for_one_module_is_left_to_a_person() {
        let changed = propose_from(&["0.9.0", "0.9.5", "1.4.0", "1.5.0"], true);
        assert_eq!(changed, TEXT.replace("1.4.0", "1.5.0"));
    }

    /// Scenario: catalog: Prerelease ignored
    #[test]
    fn a_prerelease_is_not_proposed() {
        assert_eq!(
            propose_from(&["1.4.0", "1.5.0-rc.1", "2.0.0-beta"], true),
            TEXT
        );
    }

    /// Scenario: catalog: Major version held back
    #[test]
    fn a_new_major_version_is_named_and_taken_only_on_request() {
        let published = ["1.4.0", "1.4.2", "2.0.0", "2.1.0"];
        assert_eq!(
            propose_from(&published, false),
            TEXT.replace("1.4.0", "1.4.2")
        );
        assert_eq!(
            propose_from(&published, true),
            TEXT.replace("1.4.0", "2.1.0")
        );
        let versions: Vec<String> = published.iter().map(|v| (*v).to_owned()).collect();
        assert_eq!(newer("1.4.0", &versions).major.as_deref(), Some("2.1.0"));
    }
}
