//! Whether the documents of a generated project tell the truth: links lead to
//! files, and commands, tasks and included files exist.

use std::collections::BTreeSet;

use scaffold_tree::{Tree, TreePath};

/// Everything the documents and the lists of commands name wrongly.
pub fn problems(tree: &Tree) -> Vec<String> {
    let project = Project::new(tree);
    let mut problems = Vec::new();
    for (path, file) in tree.iter() {
        let Ok(text) = std::str::from_utf8(&file.bytes) else {
            continue;
        };
        let path = path.as_str();
        let mut wrong = |what: String| problems.push(format!("{path}: {what}"));
        // The skills of OpenSpec describe any project, with examples.
        let is_foreign = path.contains("/skills/openspec");
        if has_extension(path, "md") && !is_foreign {
            for link in links(text) {
                if !project.has(&beside(path, link)) {
                    wrong(format!("the link `{link}` leads nowhere"));
                }
            }
            for command in commands(text) {
                let here = path.rsplit_once('/').map_or("", |(directory, _)| directory);
                if let Some(reason) = project.refuse(here, command) {
                    wrong(format!("`{command}`: {reason}"));
                }
            }
            for named in named_paths(text) {
                let top = named.split('/').next().unwrap_or(named);
                if project.has(top) && !project.has(named.trim_end_matches('/')) {
                    wrong(format!("`{named}` does not exist"));
                }
            }
        }
        if path == "mise.toml" {
            for command in project.task_commands() {
                if let Some(reason) = project.refuse("", &command) {
                    wrong(format!("`{command}`: {reason}"));
                }
            }
        }
        if path.ends_with("compose.yaml") {
            for include in text
                .lines()
                .filter_map(|line| line.trim().strip_prefix("- "))
            {
                if has_extension(include, "yaml") && !project.has(&beside(path, include)) {
                    wrong(format!("the included file `{include}` does not exist"));
                }
            }
        }
    }
    problems
}

fn has_extension(path: &str, extension: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, e)| e == extension)
}

struct Project<'a> {
    tree: &'a Tree,
    /// Every file and directory.
    paths: BTreeSet<String>,
    tasks: toml::Table,
}

impl<'a> Project<'a> {
    fn new(tree: &'a Tree) -> Self {
        let mut paths = BTreeSet::new();
        for (path, _) in tree.iter() {
            paths.insert(path.to_string());
            paths.extend(path.directories().map(str::to_owned));
        }
        let mut project = Self {
            tree,
            paths,
            tasks: toml::Table::new(),
        };
        let mise = project.text("mise.toml").unwrap_or_default();
        let mise: toml::Table = mise.parse().unwrap_or_default();
        if let Some(toml::Value::Table(tasks)) = mise.get("tasks") {
            project.tasks.clone_from(tasks);
        }
        project
    }

    fn has(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    fn text(&self, path: &str) -> Option<&'a str> {
        let file = self.tree.get(&TreePath::new(path).ok()?)?;
        std::str::from_utf8(&file.bytes).ok()
    }

    /// What the tasks of mise run: commands, and other tasks.
    fn task_commands(&self) -> Vec<String> {
        let texts = |value: Option<&toml::Value>| -> Vec<String> {
            match value {
                Some(toml::Value::String(text)) => vec![text.clone()],
                Some(toml::Value::Array(values)) => values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect(),
                _ => Vec::new(),
            }
        };
        self.tasks
            .values()
            .flat_map(|task| {
                let depends = texts(task.get("depends"));
                let depends = depends.into_iter().map(|task| format!("mise run {task}"));
                texts(task.get("run")).into_iter().chain(depends)
            })
            .collect()
    }

    /// Why a command cannot work in the directory `here`, or at the root of the
    /// project, if so.
    fn refuse(&self, here: &str, command: &str) -> Option<String> {
        let words: Vec<&str> = command.split_whitespace().collect();
        let has = |path: &str| self.has(&beside(&join(here, "x"), path)) || self.has(path);
        let has_script = |directory: &str, script: &str| {
            let manifest = self.text(&join(directory, "package.json"))?;
            let manifest: serde_json::Value = serde_json::from_str(manifest).ok()?;
            manifest.get("scripts")?.get(script).map(|_| ())
        };
        let is_known = match words.as_slice() {
            ["mise", "trust" | "install"] => self.has("mise.toml"),
            ["mise", "run", task, ..] => self.tasks.contains_key(*task),
            ["npm", "ci", rest @ ..] => {
                self.has(&join(option(rest, "--prefix"), "package-lock.json"))
            }
            ["npm", "--prefix", directory, "run", script, ..]
            | ["bun", "run", "--cwd", directory, script, ..] => {
                has_script(directory, script).is_some()
            }
            ["npm", "run", script, ..] => has_script(here, script).is_some(),
            ["npm", "test" | "start", ..] => has_script(here, words[1]).is_some(),
            ["npx", "--prefix", directory, ..] => self.has(&join(directory, "package-lock.json")),
            ["bun", "install" | "add", ..] => self.has("package.json"),
            ["bun", "run", program, ..] if program.contains('.') => has(program),
            // Documents name scripts of their own directory or of the root.
            // Built by the script `build`, so it is not among the sources.
            ["bun", program] if program.starts_with("dist/") => has_script(here, "build").is_some(),
            ["bun", "run", script, ..] => has_script(here, script)
                .or(has_script("", script))
                .is_some(),
            ["cp", source, _] => has(source),
            ["node", program, ..] if program.starts_with('-') => true,
            ["node", program, ..] | ["go", "run", program] => has(program),
            ["docker", "build", "."] => has("Dockerfile"),
            ["go", "get" | "test" | "build"] | ["go", "mod", "tidy"] | ["go", "test", "./..."] => {
                let mut files = self.paths.iter();
                files.any(|path| path == "go.mod" || path.ends_with("/go.mod"))
            }
            ["docker", "compose", ..] => self.has("compose.yaml"),
            // Of the system, about a file of the system.
            ["sudo", "apparmor_parser", "--replace", profile] => {
                profile.starts_with("/etc/apparmor.d/")
            }
            _ => return Some("no check knows this command".to_owned()),
        };
        (!is_known).then(|| "it is not defined in the project".to_owned())
    }
}

fn option<'a>(words: &[&'a str], name: &str) -> &'a str {
    let place = words.iter().position(|word| *word == name);
    place
        .and_then(|place| words.get(place + 1).copied())
        .unwrap_or_default()
}

fn join(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// The path a relative link in the file at `path` leads to.
fn beside(path: &str, link: &str) -> String {
    let link = link.split('#').next().unwrap_or(link);
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    for part in link.trim_end_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// The targets of links that stay in the project.
fn links(text: &str) -> impl Iterator<Item = &str> {
    text.split("](").skip(1).filter_map(|rest| {
        let target = rest.split(')').next()?;
        let is_outside = target.contains("://") || target.starts_with(['#', '<']);
        (!is_outside && !target.contains(char::is_whitespace)).then_some(target)
    })
}

/// The lines of shell blocks, and inline code that starts like a command.
fn commands(text: &str) -> Vec<&str> {
    const PROGRAMS: &[&str] = &[
        "mise ", "npm ", "npx ", "node ", "docker ", "go ", "bun ", "bunx ",
    ];
    let mut commands = Vec::new();
    let mut block: Option<&str> = None;
    for line in text.lines() {
        if let Some(language) = line.trim().strip_prefix("```") {
            block = match block {
                None => Some(language),
                Some(_) => None,
            };
            continue;
        }
        if block == Some("sh") {
            let command = line.split(" #").next().unwrap_or(line).trim();
            if !command.is_empty() {
                commands.push(command);
            }
        } else if block.is_none() {
            let inline = line.split('`').skip(1).step_by(2);
            commands.extend(inline.filter(|code| PROGRAMS.iter().any(|p| code.starts_with(p))));
        }
    }
    commands
}

/// Inline code that is a path, without the ones that stand for many.
fn named_paths(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .filter(|code| {
            code.contains('/')
                && code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_'))
        })
}

#[cfg(test)]
mod tests {
    use scaffold_tree::File;

    use super::*;

    fn tree(files: &[(&str, &str)]) -> Tree {
        let mut tree = Tree::default();
        for (path, text) in files {
            let file = File {
                bytes: text.as_bytes().to_vec(),
                executable: false,
                owner: "test".to_owned(),
            };
            tree.insert(TreePath::new(path).expect("valid"), file)
                .expect("free");
        }
        tree
    }

    /// Scenario: generated-baseline: Documents are truthful
    #[test]
    fn a_document_that_names_what_is_not_there_is_found() {
        // The real projects are checked by the matrix; this shows that the
        // check would notice.
        let mise = "[tasks.check]\nrun = \"npm --prefix tools run check\"\n[tasks.all]\ndepends = [\"gone\"]\n";
        let files = [
            ("mise.toml", mise),
            (
                "tools/package.json",
                "{\"scripts\": {\"check\": \"node x.mjs\"}}",
            ),
            ("docs/guide.md", "Text.\n"),
            ("compose.yaml", "include:\n  - infra/gone.yaml\n"),
            (
                "apps/web/package.json",
                "{\"scripts\": {\"e2e\": \"playwright test\"}}",
            ),
            (
                "README.md",
                "`bun run --cwd apps/web e2e` `bun run --cwd apps/web gone`\n\
                 [good](docs/guide.md) [out](https://example.com) [bad](docs/gone.md)\n\
                 `docs/gone/` `apps/<name>/` `mise run check` `go mod tidy`\n\
                 ```sh\nmise run test  # comment\nnpm ci --prefix tools\nmake all\n\
                 sudo apparmor_parser --replace /etc/apparmor.d/shop\nsudo apparmor_parser --replace shop\n```\n",
            ),
        ];
        assert_eq!(
            problems(&tree(&files)),
            [
                "README.md: the link `docs/gone.md` leads nowhere",
                "README.md: `bun run --cwd apps/web gone`: it is not defined in the project",
                "README.md: `go mod tidy`: it is not defined in the project",
                "README.md: `mise run test`: it is not defined in the project",
                "README.md: `npm ci --prefix tools`: it is not defined in the project",
                "README.md: `make all`: no check knows this command",
                "README.md: `sudo apparmor_parser --replace shop`: it is not defined in the project",
                "README.md: `docs/gone/` does not exist",
                "compose.yaml: the included file `infra/gone.yaml` does not exist",
                "mise.toml: `mise run gone`: it is not defined in the project",
            ]
        );
    }
}
