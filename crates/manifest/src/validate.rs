//! The rules a module must keep, checked before anything is composed.

use scaffold_tree::TreePath;

use crate::library::parses;
use crate::{Content, Kind, Library, Module, Problem};

/// Files whose own syntax uses double braces.
const BRACES_ALLOWED: &[&str] = &["vue", "html", "svelte", "tmpl", "gotmpl", "hbs"];

/// Checks one module on its own.
pub(crate) fn module(directory: &str, module: &Module) -> Vec<Problem> {
    let mut problems = Vec::new();
    let manifest = format!("{directory}/module.toml");
    let expected = directory.replace('/', ".");
    if module.id() != expected {
        problems.push(Problem::new(
            &manifest,
            format!(
                "the id `{}` must be `{expected}`, like its directory",
                module.id()
            ),
        ));
    }
    let root = &module.manifest.placement.root;
    if let Err(message) = check_root(root) {
        problems.push(Problem::new(&manifest, message));
    }
    if root.contains("{libs_") && module.manifest.module.ecosystem.is_none() {
        problems.push(Problem::new(
            &manifest,
            "a library needs an `ecosystem`, which names its directory",
        ));
    }
    for path in &module.manifest.placement.executable {
        if !module.files.contains_key(path) {
            problems.push(Problem::new(
                &manifest,
                format!("`{path}` is declared executable and is not in files/"),
            ));
        }
    }
    for check in &module.manifest.checks {
        if check.name.is_empty() || check.run.is_empty() {
            problems.push(Problem::new(
                &manifest,
                "a check needs a name and a command",
            ));
        }
    }
    let own = module.files.iter().map(|(p, c)| (format!("files/{p}"), c));
    let project = module.project_files.iter().map(|(path, content)| {
        let source = if let Some(name) = path.strip_prefix(".principles/") {
            format!("principles/{name}")
        } else if let Some(below) = path.strip_prefix(".agents/skills/") {
            format!("skills/{below}")
        } else {
            format!("project/{path}")
        };
        (source, content)
    });
    for (path, content) in own.chain(project) {
        let place = format!("{directory}/{path}");
        if path.starts_with("principles/") {
            problems.extend(check_principles(&place, content));
        }
        problems.extend(check_placeholders(
            &place,
            &path,
            content.text().unwrap_or_default(),
        ));
    }
    if module.manifest.lock.is_some() && module.manifest.module.kind != Kind::Ecosystem {
        problems.push(Problem::new(
            &manifest,
            "only a module of kind `ecosystem` has a `[lock]`",
        ));
    }
    for shared in module.shared.iter().chain(&module.without_lock) {
        let place = format!("{directory}/{}", shared.source);
        if let Err(reason) = parses(&shared.format, &shared.text) {
            problems.push(Problem::new(
                &place,
                format!("is not valid {}: {reason}", shared.format),
            ));
        }
        problems.extend(check_placeholders(&place, &shared.source, &shared.text));
    }
    problems
}

/// Checks what modules say about each other.
pub(crate) fn relations(library: &Library) -> Vec<Problem> {
    let mut problems = Vec::new();
    for module in library.iter() {
        let place = format!("{}/module.toml", module.id().replace('.', "/"));
        let mut problem = |message: String| problems.push(Problem::new(&place, message));
        let manifest = &module.manifest;
        for id in &manifest.requires.modules {
            match library.get(id) {
                None => problem(format!(
                    "`{}` requires `{id}`, which does not exist",
                    module.id()
                )),
                Some(required) if required.manifest.module.kind > manifest.module.kind => {
                    problem(format!(
                        "`{}` requires `{id}`, which is composed after it",
                        module.id()
                    ));
                }
                Some(_) if manifest.conflicts.modules.contains(id) => {
                    problem(format!(
                        "`{}` both requires and refuses `{id}`",
                        module.id()
                    ));
                }
                Some(_) => {}
            }
        }
        for id in manifest
            .conflicts
            .modules
            .iter()
            .chain(&manifest.interaction.interacts_with)
        {
            if library.get(id).is_none() {
                problem(format!(
                    "`{}` names `{id}`, which does not exist",
                    module.id()
                ));
            }
        }
    }
    problems
}

fn check_root(root: &str) -> Result<(), String> {
    if root.is_empty() {
        return Ok(());
    }
    let filled = root
        .replace("{libs_core}", "libs")
        .replace("{libs_utils}", "libs")
        .replace("{service}", "service");
    if filled.contains(['{', '}']) {
        return Err(format!(
            "`{root}` holds a name other than {{service}}, {{libs_core}} and {{libs_utils}}"
        ));
    }
    TreePath::new(&filled)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Every principle says what it asks, why, and what checks it.
fn check_principles(place: &str, content: &Content) -> Option<Problem> {
    let text = content.text().unwrap_or_default();
    let count = |label: &str| text.matches(label).count();
    let rules = count("**Rule.**");
    let complete = rules > 0 && count("**Why.**") == rules && count("**Checked by.**") == rules;
    (!complete).then(|| {
        Problem::new(
            place,
            "every principle needs one **Rule.**, one **Why.** and one **Checked by.**",
        )
    })
}

fn check_placeholders(place: &str, path: &str, text: &str) -> Vec<Problem> {
    let extension = path.rsplit('.').next().unwrap_or_default();
    if BRACES_ALLOWED.contains(&extension) {
        return Vec::new();
    }
    text.lines()
        .enumerate()
        // `${{` is an expression of a GitHub workflow.
        .filter(|(_, line)| line.replace("${{", "").contains("{{"))
        .map(|(index, _)| {
            Problem::new(
                format!("{place}:{}", index + 1),
                "holds a `{{` placeholder; write the sample identity instead",
            )
        })
        .collect()
}
