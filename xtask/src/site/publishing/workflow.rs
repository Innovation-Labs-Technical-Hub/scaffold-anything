//! Reads the workflow that publishes the site as far as its guards need: the
//! blocks of its YAML, its conditions, and its script, which it runs.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FILE: &str = "publish-docs.yml";

pub fn read(workflow: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../.github/workflows")
        .join(workflow);
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{workflow}: {error}"));
    text.replace("\r\n", "\n")
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The keys of a block with their values. A value is the text after the colon,
/// a folded or literal text as GitHub reads it, or the block nested below.
pub fn entries(block: &str) -> BTreeMap<String, String> {
    let lines: Vec<&str> = block
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect();
    let written = lines.iter().filter(|line| !line.trim().is_empty());
    let Some(level) = written.map(|line| indent(line)).min() else {
        return BTreeMap::new();
    };
    let mut found = BTreeMap::new();
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        at += 1;
        if line.trim().is_empty() || indent(line) != level {
            continue;
        }
        let Some((key, value)) = line.trim().split_once(':') else {
            continue;
        };
        let start = at;
        while at < lines.len() && (lines[at].trim().is_empty() || indent(lines[at]) > level) {
            at += 1;
        }
        let nested = &lines[start..at];
        let value = value.trim();
        let value = value.split_once(" #").map_or(value, |(value, _)| value);
        let value = match value {
            "" => nested.join("\n"),
            ">-" => nested
                .iter()
                .map(|l| l.trim())
                .collect::<Vec<_>>()
                .join(" "),
            "|" => dedented(nested),
            value => value.trim_matches('"').to_owned(),
        };
        found.insert(key.to_owned(), value.trim_end().to_owned());
    }
    found
}

fn dedented(lines: &[&str]) -> String {
    let written = lines.iter().filter(|line| !line.trim().is_empty());
    let level = written.map(|line| indent(line)).min().unwrap_or_default();
    let lines: Vec<&str> = lines
        .iter()
        .map(|line| line.get(level..).unwrap_or_default())
        .collect();
    lines.join("\n")
}

/// The jobs of the workflow by their key.
pub fn jobs() -> BTreeMap<String, BTreeMap<String, String>> {
    entries(&entries(&read(FILE))["jobs"])
        .into_iter()
        .map(|(key, block)| (key, entries(&block)))
        .collect()
}

/// The steps of a job, in their order.
pub fn steps(job: &str) -> Vec<BTreeMap<String, String>> {
    let block = jobs()[job]["steps"].clone();
    let level = block
        .lines()
        .find(|line| line.trim_start().starts_with("- "));
    let level = level.map(indent).expect("a step");
    let mut steps: Vec<String> = Vec::new();
    for line in block.lines() {
        if indent(line) == level && line.trim_start().starts_with("- ") {
            steps.push(format!("{}\n", line.replacen("- ", "  ", 1)));
        } else if let Some(step) = steps.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    steps.iter().map(|step| entries(step)).collect()
}

/// What an operand of a condition stands for.
fn operand(written: &str, context: &BTreeMap<String, String>) -> String {
    if let Some(literal) = written.strip_prefix('\'') {
        return literal.strip_suffix('\'').expect("a literal").to_owned();
    }
    // GitHub reads an output that no step set as empty.
    if written.starts_with("steps.") {
        return context.get(written).cloned().unwrap_or_default();
    }
    context
        .get(written)
        .unwrap_or_else(|| panic!("`{written}` is nothing these tests know"))
        .clone()
}

/// Whether a condition holds. Comparisons joined by `&&` and `||` are all it
/// may be made of; anything else fails the test.
pub fn holds(condition: &str, context: &BTreeMap<String, String>) -> bool {
    condition.split("||").any(|all| {
        all.split("&&").all(|comparison| {
            let equal = comparison.contains("==");
            let operator = if equal { "==" } else { "!=" };
            let (left, right) = comparison.split_once(operator).expect("a comparison");
            (operand(left.trim(), context) == operand(right.trim(), context)) == equal
        })
    })
}

/// The value of `${{ name }}`, or the text itself.
pub fn evaluated(written: &str, context: &BTreeMap<String, String>) -> String {
    let inner = written
        .strip_prefix("${{")
        .and_then(|rest| rest.strip_suffix("}}"));
    inner.map_or_else(|| written.to_owned(), |name| operand(name.trim(), context))
}

/// A run of `ci` as GitHub tells the workflow about it: a push to `main` of this
/// repository that passed.
pub fn push_to_main() -> BTreeMap<String, String> {
    [
        ("github.repository", "owner/name"),
        ("github.token", "token"),
        ("github.event.workflow_run.event", "push"),
        ("github.event.workflow_run.head_branch", "main"),
        (
            "github.event.workflow_run.head_repository.full_name",
            "owner/name",
        ),
        ("github.event.workflow_run.conclusion", "success"),
        ("github.event.workflow_run.head_sha", "0123abc"),
        ("github.event.workflow_run.run_number", "70"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

/// What `gh` answers in these tests: `RUNS` for the runs of `ci`, only the first
/// line of them without `--paginate`, and `ATTEMPTS` for one attempt of a run.
const GH: &str = r#"gh() {
  [ -n "${GH_TOKEN:-}" ] && [ "$1" = api ] && [ -z "${DOWN:-}" ] || return 4
  shift
  local pages=first
  if [ "$1" = --paginate ]; then pages=all; shift; fi
  case "$1" in
    "repos/owner/name/actions/workflows/ci.yml/runs?branch=main&event=push&per_page=100")
      if [ "${pages}" = all ]; then printf '%s\n' "${RUNS}"; else printf '%s\n' "${RUNS%%$'\n'*}"; fi ;;
    repos/owner/name/actions/runs/*)
      local attempt conclusion
      while read -r attempt conclusion; do
        if [ "${attempt}" = "${1#repos/owner/name/actions/runs/}" ]; then
          echo "${conclusion}"
          return 0
        fi
      done <<< "${ATTEMPTS}"
      return 1 ;;
    *) return 1 ;;
  esac
}
"#;

/// The `bash` of the runner; on Windows the one of Git, not the one of WSL.
fn bash() -> PathBuf {
    if !cfg!(windows) {
        return "bash".into();
    }
    let git = Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git runs");
    let git = PathBuf::from(String::from_utf8_lossy(&git.stdout).trim());
    git.ancestors()
        .map(|directory| directory.join("bin/bash.exe"))
        .find(|bash| bash.is_file())
        .expect("the bash of Git")
}

/// Runs the script of a step as the runner does, with the variables the step
/// names. Gives back the outputs it wrote, or what it said when it failed.
pub fn run_step(
    step: &BTreeMap<String, String>,
    answers: &[(&str, &str)],
) -> Result<BTreeMap<String, String>, String> {
    assert_eq!(step["shell"], "bash");
    let directory = tempfile::tempdir().expect("a directory");
    let script = directory.path().join("step.sh");
    fs::write(&script, format!("{GH}{}\n", step["run"])).expect("the script");
    let output = directory.path().join("output");
    fs::write(&output, "").expect("the outputs");
    let context = push_to_main();
    let mut command = Command::new(bash());
    command
        .args(["--noprofile", "--norc", "-eo", "pipefail"])
        .arg(&script)
        .env_remove("GH_TOKEN")
        .env_remove("DOWN")
        .env("GITHUB_REPOSITORY", &context["github.repository"])
        .env("GITHUB_OUTPUT", &output)
        .envs(answers.iter().copied());
    for (name, value) in entries(&step["env"]) {
        command.env(name, evaluated(&value, &context));
    }
    let ran = command.output().expect("bash runs");
    if !ran.status.success() {
        let said = [ran.stdout, ran.stderr].concat();
        return Err(String::from_utf8_lossy(&said).into_owned());
    }
    let written = fs::read_to_string(&output).expect("the outputs");
    Ok(written
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect())
}
