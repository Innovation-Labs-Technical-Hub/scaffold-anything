//! Whether a commit may be released: the newest run of each workflow that
//! proves it, on that commit, passed with every job that counts, and nothing the
//! documentation site is made of says that something in it is not released.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::release::{counted, unreleased};

/// A workflow that proves a commit, and every job a full run of it has.
pub struct Proof {
    pub workflow: &'static str,
    pub jobs: &'static [&'static str],
    /// Whether a job counts only when it proves something the tool offers.
    pub by_offer: bool,
}

/// Tiers 4 and 5 of `.design/ci-matrix.md`.
pub const PROOFS: [Proof; 2] = [
    Proof {
        workflow: "ci.yml",
        jobs: &[
            "check",
            "first-project",
            "restarts (ubuntu-24.04)",
            "restarts (macos-26)",
            "restarts (windows-2025)",
        ],
        by_offer: false,
    },
    Proof {
        workflow: "platforms.yml",
        jobs: &[
            "project",
            "android",
            "ios",
            "desktop (ubuntu-24.04)",
            "desktop (macos-26)",
            "desktop (windows-2025)",
        ],
        by_offer: true,
    },
];

/// What the gate found.
pub struct Verdict {
    /// Why the commit cannot be released; nothing when it can.
    pub refusals: Vec<String>,
    /// The jobs that did not count, by workflow.
    pub not_counted: Vec<String>,
}

/// Judges `commit`. `ask` answers a path of the API of GitHub, and `file` reads
/// a file as it is in that commit.
pub fn judge(
    commit: &str,
    ask: &dyn Fn(&str) -> Result<Value, String>,
    file: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Verdict, String> {
    // It goes into the paths, and only a full one names one commit.
    if commit.len() != 40 || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("`{commit}` is not the full hash of a commit"));
    }
    let mut refusals = Vec::new();
    let mut not_counted = Vec::new();
    for proof in &PROOFS {
        let workflow = proof.workflow;
        let excused = if proof.by_offer {
            let source = file(&format!(".github/workflows/{workflow}"))?;
            counted::not_counted(&source, &file("catalog/options.toml")?)?
        } else {
            BTreeSet::new()
        };
        if !excused.is_empty() {
            let jobs: Vec<&str> = excused.iter().map(String::as_str).collect();
            not_counted.push(format!("{workflow}: {}", jobs.join(", ")));
        }
        if proof.jobs.iter().all(|job| excused.contains(key(job))) {
            continue;
        }
        let answer = ask(&format!(
            "repos/{{owner}}/{{repo}}/actions/workflows/{workflow}/runs?head_sha={commit}&per_page=100"
        ))?;
        let Some(run) = newest(list(&answer, "workflow_runs")?) else {
            refusals.push(format!("{workflow}: no run of this commit"));
            continue;
        };
        let url = text(run, "html_url");
        if text(run, "status") != "completed" {
            refusals.push(format!(
                "{workflow}: its newest run has not finished ({url})"
            ));
            continue;
        }
        let id = run["id"]
            .as_u64()
            .ok_or_else(|| format!("{workflow}: a run without a number"))?;
        let answer = ask(&format!(
            "repos/{{owner}}/{{repo}}/actions/runs/{id}/jobs?filter=latest&per_page=100"
        ))?;
        let jobs = list(&answer, "jobs")?;
        let problems = job_problems(proof, &excused, jobs);
        // A run can fail as a whole without a job that did.
        let every_job_passed = jobs.iter().all(|job| text(job, "conclusion") == "success");
        if every_job_passed && problems.is_empty() && text(run, "conclusion") != "success" {
            let conclusion = text(run, "conclusion");
            refusals.push(format!(
                "{workflow}: its newest run ended with {conclusion} ({url})"
            ));
        }
        refusals.extend(
            problems
                .into_iter()
                .map(|problem| format!("{workflow}: {problem} ({url})")),
        );
    }
    refusals.extend(unreleased::refusals(commit, ask, file)?);
    Ok(Verdict {
        refusals,
        not_counted,
    })
}

/// The key of a job in its workflow, without the system of a matrix.
fn key(job: &str) -> &str {
    job.split_once(" (").map_or(job, |(key, _)| key)
}

/// The run that was started last, of those that tested the commit itself. A run
/// for a pull request tests what a merge would give.
fn newest(runs: &[Value]) -> Option<&Value> {
    runs.iter()
        .filter(|run| !text(run, "event").starts_with("pull_request"))
        .max_by_key(|run| text(run, "run_started_at"))
}

/// Every job that counts and did not pass, or is not there.
fn job_problems(proof: &Proof, excused: &BTreeSet<String>, jobs: &[Value]) -> Vec<String> {
    let counts = |name: &str| !excused.contains(key(name));
    let failed = jobs
        .iter()
        .filter(|job| counts(text(job, "name")) && text(job, "conclusion") != "success")
        .map(|job| {
            let (name, conclusion) = (text(job, "name"), text(job, "conclusion"));
            format!("the job `{name}` ended with {conclusion}")
        });
    let missing = proof
        .jobs
        .iter()
        .filter(|expected| counts(expected))
        .filter(|expected| !jobs.iter().any(|job| text(job, "name") == **expected))
        .map(|expected| format!("the job `{expected}` did not run"));
    failed.chain(missing).collect()
}

fn list<'a>(answer: &'a Value, key: &str) -> Result<&'a [Value], String> {
    answer[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("GitHub answered without `{key}`"))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// Why this tag cannot name a release of this version.
pub fn tag_refusal(tag: &str, version: &str) -> Option<String> {
    (tag.strip_prefix('v') != Some(version)).then(|| {
        format!(
            "the tag is `{tag}`, and the command of this commit is version `{version}`, whose tag is `v{version}`"
        )
    })
}

#[cfg(test)]
mod tests;
