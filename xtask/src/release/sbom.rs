//! The bill of materials of a command, in the form of `CycloneDX`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::release::licenses::{self, of_key};

/// The bill of the command of `version`, from what `cargo metadata` says for
/// one system. It holds no time and no serial number, so the same build writes
/// the same bill.
pub fn text(metadata: &Value, version: &str) -> Result<String, String> {
    let libraries = licenses::linked(metadata)?;
    let needs = licenses::needs(metadata);
    let refs: BTreeMap<&str, String> = libraries
        .iter()
        .map(|library| (of_key(library, "id"), purl(library)))
        .collect();
    let command = format!("pkg:generic/scaffold@{version}");
    let mut dependencies = vec![json!({
        "ref": command,
        "dependsOn": depends(licenses::command(metadata)?, &needs, &refs),
    })];
    let mut components = Vec::new();
    for library in libraries {
        let id = of_key(library, "id");
        let mut component = json!({
            "type": "library",
            "bom-ref": refs[id],
            "name": of_key(library, "name"),
            "version": of_key(library, "version"),
            "purl": refs[id],
        });
        // Cargo still reads the old form with a slash; SPDX does not.
        let license = of_key(library, "license").replace('/', " OR ");
        if !license.is_empty() {
            component["licenses"] = json!([{ "expression": license }]);
        }
        components.push(component);
        dependencies.push(json!({ "ref": refs[id], "dependsOn": depends(id, &needs, &refs) }));
    }
    let bill = json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": { "component": {
            "type": "application",
            "bom-ref": command,
            "name": "scaffold",
            "version": version,
        } },
        "components": components,
        "dependencies": dependencies,
    });
    serde_json::to_string_pretty(&bill)
        .map(|bill| bill + "\n")
        .map_err(|error| format!("bill of materials: {error}"))
}

/// The package URL of a library of the registry.
fn purl(library: &Value) -> String {
    // A plus sign of a version has to be written as its code.
    let version = of_key(library, "version").replace('+', "%2B");
    format!("pkg:cargo/{}@{version}", of_key(library, "name"))
}

/// The libraries `id` needs. A package of this repository is not in the bill,
/// so what it needs counts as needed by the one that needs it.
fn depends<'a>(
    id: &str,
    needs: &BTreeMap<&str, Vec<&str>>,
    refs: &'a BTreeMap<&str, String>,
) -> BTreeSet<&'a str> {
    let mut open: Vec<&str> = needs.get(id).cloned().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut found = BTreeSet::new();
    while let Some(id) = open.pop() {
        if !seen.insert(id) {
            continue;
        }
        match refs.get(id) {
            Some(library) => {
                found.insert(library.as_str());
            }
            None => open.extend(needs.get(id).into_iter().flatten()),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn package(name: &str, source: &Value, license: &str) -> Value {
        json!({ "id": name, "name": name, "version": "2.0.0", "license": license, "source": source })
    }

    fn node(id: &str, needs: &[(&str, Value)]) -> Value {
        let deps: Vec<Value> = needs
            .iter()
            .map(|(on, kind)| json!({ "pkg": on, "dep_kinds": [{ "kind": kind }] }))
            .collect();
        json!({ "id": id, "deps": deps })
    }

    /// The command needs `direct` itself and `indirect` through `own`, a
    /// library of this repository.
    fn metadata() -> Value {
        let registry = json!("registry");
        json!({
            "packages": [
                package("scaffold-cli", &Value::Null, "MIT"),
                package("own", &Value::Null, "MIT"),
                package("direct", &registry, "MIT OR Apache-2.0"),
                package("indirect", &registry, "MIT/Apache-2.0"),
                package("for-tests", &registry, "MIT"),
            ],
            "resolve": { "nodes": [
                node("scaffold-cli", &[
                    ("own", Value::Null),
                    ("direct", Value::Null),
                    ("for-tests", json!("dev")),
                ]),
                node("own", &[("indirect", Value::Null)]),
                node("direct", &[("indirect", Value::Null)]),
                node("indirect", &[]),
                node("for-tests", &[]),
            ] },
        })
    }

    /// Scenario: release: Bill of materials
    #[test]
    fn the_bill_names_every_library_of_the_command_and_which_needs_which() {
        let bill = text(&metadata(), "1.0.0").expect("listed");
        let bill: Value = serde_json::from_str(&bill).expect("JSON");

        assert_eq!(bill["bomFormat"], "CycloneDX");
        assert_eq!(bill["specVersion"], "1.5");
        assert_eq!(bill["version"], 1);
        let command = &bill["metadata"]["component"];
        assert_eq!(command["name"], "scaffold");
        assert_eq!(command["version"], "1.0.0");
        assert_eq!(command["type"], "application");

        let library = |name: &str, license: &str| {
            let purl = format!("pkg:cargo/{name}@2.0.0");
            json!({
                "type": "library",
                "bom-ref": purl,
                "name": name,
                "version": "2.0.0",
                "purl": purl,
                "licenses": [{ "expression": license }],
            })
        };
        assert_eq!(
            bill["components"],
            json!([
                library("direct", "MIT OR Apache-2.0"),
                // Cargo still reads the old form with a slash; SPDX does not.
                library("indirect", "MIT OR Apache-2.0"),
            ])
        );
        let needs = |from: &Value, on: &[&str]| {
            let on: Vec<String> = on.iter().map(|n| format!("pkg:cargo/{n}@2.0.0")).collect();
            json!({ "ref": from, "dependsOn": on })
        };
        assert_eq!(
            bill["dependencies"],
            json!([
                needs(&command["bom-ref"], &["direct", "indirect"]),
                needs(&json!("pkg:cargo/direct@2.0.0"), &["indirect"]),
                needs(&json!("pkg:cargo/indirect@2.0.0"), &[]),
            ])
        );
    }
}
