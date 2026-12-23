use std::collections::BTreeSet;

use scaffold_manifest::Problem;
use serde::Deserialize;

/// Every version the modules may use.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Versions {
    /// Which licenses are accepted without a reason.
    pub licenses: Licenses,
    /// The pinned versions.
    #[serde(default, rename = "version")]
    pub pins: Vec<Pin>,
}

/// The accepted licenses.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Licenses {
    /// License identifiers from the SPDX list.
    pub allow: Vec<String>,
}

/// One pinned version.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    /// Its source and name: `npm:<package>`, `go:<module>`, `tool:<name>`,
    /// `image:<name>` or `action:<owner>/<repository>`.
    pub id: String,
    /// The exact version, an image tag with its digest, or a commit SHA.
    pub version: String,
    /// Its license, as an identifier from the SPDX list.
    pub license: String,
    /// Why a license outside the allow list is accepted.
    pub exception: Option<String>,
    /// The one module this version is for, next to the pin for all others.
    pub only_for: Option<String>,
    /// Why that module needs a version of its own.
    pub reason: Option<String>,
}

impl Versions {
    /// The pin with this id that holds for `module`.
    #[must_use]
    pub fn get(&self, id: &str, module: &str) -> Option<&Pin> {
        let with = |only_for| {
            let mut pins = self.pins.iter();
            pins.find(|pin| pin.id == id && pin.only_for.as_deref() == only_for)
        };
        with(Some(module)).or_else(|| with(None))
    }

    /// Checks the pins on their own: exact, once each, with a license.
    pub(crate) fn problems(&self, place: &str) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut seen = BTreeSet::new();
        for pin in &self.pins {
            let id = &pin.id;
            let mut problem = |message| problems.push(Problem::new(place, message));
            if !seen.insert((id, &pin.only_for)) {
                problem(format!("`{id}` is pinned twice"));
            }
            let has_reason = pin
                .reason
                .as_ref()
                .is_some_and(|why| !why.trim().is_empty());
            if pin.only_for.is_some() != has_reason {
                problem(format!(
                    "`{id}` {}: `only_for` and `reason` go together",
                    pin.version
                ));
            }
            if !is_exact(id, &pin.version) {
                problem(format!(
                    "`{id}` has `{}`, not an exact version",
                    pin.version
                ));
            }
            let excepted = pin
                .exception
                .as_ref()
                .is_some_and(|reason| !reason.trim().is_empty());
            if !self.licenses.allow.contains(&pin.license) && !excepted {
                problem(format!(
                    "`{id}` has the license `{}`, which is not allowed and has no exception",
                    pin.license
                ));
            }
        }
        problems
    }
}

/// Whether `version` names exactly one version of `id`.
#[must_use]
pub fn is_exact(id: &str, version: &str) -> bool {
    if id.starts_with("action:") {
        return version.len() == 40 && version.chars().all(|c| c.is_ascii_hexdigit());
    }
    if id.starts_with("image:") {
        return version.split_once("@sha256:").is_some_and(|(tag, digest)| {
            !tag.is_empty() && digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit())
        });
    }
    let (numbers, rest) = version
        .find(['-', '+'])
        .map_or((version, ""), |at| version.split_at(at));
    let numbers: Vec<&str> = numbers.split('.').collect();
    numbers.len() == 3
        && numbers
            .iter()
            .all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '+' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_version_is_exact() {
        for (id, version) in [
            ("npm:a", "1.2.3"),
            ("npm:a", "1.2.3-rc.1"),
            ("tool:java", "25.0.1+8"),
        ] {
            assert!(is_exact(id, version), "{version}");
        }
        for version in [
            "latest",
            "^1.2.3",
            "~1.2.3",
            "1.x",
            "1.2",
            "*",
            ">=1.2.3",
            "1.2.3 || 2.0.0",
            "",
            "lts",
            "1.2.*",
        ] {
            assert!(!is_exact("npm:a", version), "{version}");
        }
        assert!(!is_exact("image:postgres", "18.1"));
        assert!(!is_exact("action:actions/checkout", "v6"));
        let digest = "a".repeat(64);
        assert!(is_exact("image:postgres", &format!("18.1@sha256:{digest}")));
    }
}
