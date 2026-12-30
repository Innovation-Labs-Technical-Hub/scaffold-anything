//! What somebody needs for a first use: what Windows does with the command, the
//! tools a project needs and how each offered combination is created. The page
//! of a release says it, and the README has to say the same.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use scaffold_answers::{Answers, Project, Slug};
use scaffold_compose::Engine;
use scaffold_tree::{Tree, TreePath};
use toml::{Table, Value};

/// The heading of the part about Windows.
pub const WINDOWS_TITLE: &str = "If Windows stops the program";
/// The heading of the part about tools.
pub const TOOLS_TITLE: &str = "What a project needs";
/// The heading of the part about answers.
pub const CREATE_TITLE: &str = "Create a tested combination";

/// What Microsoft says, on its own pages. Nothing here was seen.
pub const WINDOWS: &str = "\
This has not been tried: nobody has seen Windows warn about this program or block it. Microsoft says
what Windows does with a program that is not signed, as this one is:

- SmartScreen checks downloaded files. For one without a signature and without a record of safe
  downloads it warns with \"Windows protected your PC\", and you have to choose Run anyway before
  the program runs; the policy of an organisation can prevent that
  (<https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation>).
  Only do that for a download whose check said `True`.
- Smart App Control, where it is on, blocks an unsigned program that Microsoft's service cannot
  tell to be safe, and there is no way to let one program through
  (<https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions>).
  Leave it on: a computer with it may not run this program.
";

/// What is said before anybody downloads.
pub const UNSIGNED: &str = "The builds are not signed or notarised, so macOS may block the program \
and Windows may warn about it or block it.";

/// The heading of the part about macOS.
pub const MACOS_TITLE: &str = "If macOS blocks the program";
/// What Apple says, on its own page. Nothing here was seen.
pub const MACOS: &str = "\
This has not been tried on a Mac. Apple says how to allow a program that macOS blocked: in System
Settings, under Privacy & Security, with Open Anyway (<https://support.apple.com/102445>).
Only do that for a download whose check said `OK`.
";

/// The heading of the part about what nobody tried.
pub const NOT_TRIED_TITLE: &str = "What was not tried with the apps";
/// What the checks of the apps leave out. `platforms.yml` says what they do.
pub const NOT_TRIED: &str = "\
The checks of this repository use the mobile app on an emulator of Android and build it for iOS.
The iOS app was built and never opened, and no real phone was used. The desktop app is made and
opened on Linux, macOS and Windows until its screens reach a stand-in for the web app. It was also
used by hand with an account on Windows; on Linux and macOS nobody signed in. Neither app was signed
with a publisher's key or put into a store.
";

const PREFACE: &str = "\
Without options, `scaffold new <directory>` asks its questions. The names of the combinations are not
arguments of the command: to create a listed one, run its command below, where `scaffold` stands for
the path of the command you unpacked.

An answers file is TOML. It has to hold `schema = 1`, the number of its format; every other key
answers a question, and what is left out takes its default. The project is named after its
directory. Keep the file outside that directory: a new project goes only into a new or empty
directory, or a fresh Git repository.
";

/// The names people know the tools of `mise.toml` by.
const NAMES: [(&str, &str); 4] = [
    ("node", "Node.js"),
    ("bun", "Bun"),
    ("go", "Go"),
    ("golangci-lint", "golangci-lint"),
];

/// A tested combination the command offers.
struct Offered {
    id: String,
    /// What the catalog answers for it; the rest takes its default.
    answers: Table,
    tree: Tree,
}

fn offered() -> Result<Vec<Offered>, String> {
    let engine = Engine::load(&scaffold_sources::embedded(), env!("CARGO_PKG_VERSION"));
    let engine = engine.map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })?;
    // To see which options a combination holds, also those not offered.
    let engine = engine.with_held_back();
    let mut offered = Vec::new();
    for (id, choices) in engine.combinations()? {
        let answered = engine.questions().resolve(&choices);
        let answered = answered.map_err(|error| format!("{id}: {error}"))?;
        let mut options = answered.iter().flat_map(|answer| &answer.options);
        if options.any(|option| option.held_back.is_some()) {
            continue;
        }
        let answers = Answers {
            project: Project {
                name: "Sample".to_owned(),
                slug: Slug::new("sample").map_err(|error| error.to_string())?,
                copyright_holder: "Acme".to_owned(),
                year: 2026,
            },
            choices: answered.into_iter().map(|a| (a.key, a.choice)).collect(),
        };
        let tree = engine.generate(&answers);
        let tree = tree.map_err(|error| format!("{id}: {error}"))?;
        let combinations = &engine.catalog().combinations;
        let answers = combinations.iter().find(|one| one.id == id);
        let answers = answers.map_or_default(|one| one.answers.clone());
        offered.push(Offered { id, answers, tree });
    }
    Ok(offered)
}

/// The tools a project names, and whether it has containers.
pub fn tools(tree: &Tree) -> Result<String, String> {
    let path = TreePath::new("mise.toml").map_err(|error| error.to_string())?;
    let file = tree.get(&path).ok_or("a project without mise.toml")?;
    let mise: Table = String::from_utf8_lossy(&file.bytes)
        .parse()
        .map_err(|error| format!("mise.toml: {error}"))?;
    let named = mise.get("tools").and_then(Value::as_table);
    let mut tools = Vec::new();
    for (tool, version) in named.into_iter().flatten() {
        let name = NAMES.iter().find(|(known, _)| known == tool);
        let (_, name) = name.ok_or_else(|| format!("`{tool}` has no name for people"))?;
        let version = version.as_str().ok_or("a tool without a version")?;
        tools.push(format!("{name} {version}"));
    }
    // Node.js first: every project needs it.
    tools.sort_by_key(|tool| (!tool.starts_with("Node.js"), tool.clone()));
    let has_containers = tree
        .iter()
        .any(|(path, _)| path.as_str().starts_with("infra/docker/compose/"));
    if has_containers {
        tools.push("Docker with Compose 2.24 or newer".to_owned());
    }
    Ok(tools.join(", "))
}

/// Which tools a project of each offered combination needs.
pub fn needs() -> Result<String, String> {
    let mut rows: Vec<(String, BTreeSet<String>)> = Vec::new();
    for one in offered()? {
        let tools = tools(&one.tree)?;
        let id = format!("`{}`", one.id);
        match rows.iter_mut().find(|(known, _)| *known == tools) {
            Some((_, ids)) => {
                ids.insert(id);
            }
            None => rows.push((tools, BTreeSet::from([id]))),
        }
    }
    let mut needs = "\
`scaffold` itself needs none of these; setting up and running a project does. The versions are those
the project names in its `mise.toml`, and [mise](https://mise.jdx.dev) can install all but Docker.
Instead of Docker you can name your own PostgreSQL and mail server in the settings of the project.
The mobile and the desktop app also need what their systems build with, such as Android Studio,
Xcode or the web view of Linux, which `mise.toml` does not install. `apps/mobile/README.md` and
`apps/desktop/README.md` of a project name it.

| Combination | Tools |
| --- | --- |
"
    .to_owned();
    for (tools, ids) in rows {
        let ids: Vec<String> = ids.into_iter().collect();
        let _ = writeln!(needs, "| {} | {tools} |", ids.join(", "));
    }
    Ok(needs)
}

/// The command for each offered combination, with the answers file it reads.
pub fn creation() -> Result<String, String> {
    let mut creation = PREFACE.to_owned();
    for Offered { id, answers, .. } in offered()? {
        if answers.is_empty() {
            let _ = write!(
                creation,
                "\nEvery default, for `{id}`:\n\n```sh\nscaffold new shop-{id} --default\n```\n"
            );
            continue;
        }
        let _ = write!(
            creation,
            "\nSave as `{id}.toml`, for `{id}`:\n\n```toml\nschema = 1\n\n{answers}```\n\n\
             ```sh\nscaffold new shop-{id} --answers {id}.toml\n```\n"
        );
    }
    Ok(creation)
}

#[cfg(test)]
mod tests;
