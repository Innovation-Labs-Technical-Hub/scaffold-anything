//! Whether a commit may be released: the newest run of each workflow that
//! proves it, on that commit, passed with every job.

use serde_json::Value;

/// A workflow that proves a commit, and every job a full run of it has.
pub struct Proof {
    pub workflow: &'static str,
    pub jobs: &'static [&'static str],
}

/// Tiers 4 and 5 of `.design/ci-matrix.md`.
pub const PROOFS: [Proof; 2] = [
    Proof {
        workflow: "ci.yml",
        jobs: &["check", "first-project"],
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
    },
];

/// Why `commit` cannot be released; nothing when it can. `ask` answers a path
/// of the API of GitHub.
pub fn refusals(
    commit: &str,
    ask: &dyn Fn(&str) -> Result<Value, String>,
) -> Result<Vec<String>, String> {
    // It goes into the paths, and only a full one names one commit.
    if commit.len() != 40 || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("`{commit}` is not the full hash of a commit"));
    }
    let mut refusals = Vec::new();
    for proof in &PROOFS {
        let workflow = proof.workflow;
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
        let problems = job_problems(proof, list(&answer, "jobs")?);
        // A run can fail as a whole without a job that did.
        if problems.is_empty() && text(run, "conclusion") != "success" {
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
    Ok(refusals)
}

/// The run that was started last, of those that tested the commit itself. A run
/// for a pull request tests what a merge would give.
fn newest(runs: &[Value]) -> Option<&Value> {
    runs.iter()
        .filter(|run| !text(run, "event").starts_with("pull_request"))
        .max_by_key(|run| text(run, "run_started_at"))
}

/// Every job that did not pass, and every job of the proof that is not there.
fn job_problems(proof: &Proof, jobs: &[Value]) -> Vec<String> {
    let failed = jobs
        .iter()
        .filter(|job| text(job, "conclusion") != "success")
        .map(|job| {
            let (name, conclusion) = (text(job, "name"), text(job, "conclusion"));
            format!("the job `{name}` ended with {conclusion}")
        });
    let missing = proof
        .jobs
        .iter()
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
mod tests {
    use serde_json::json;

    use super::*;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// A run of a workflow and its jobs with their conclusions.
    struct Run {
        workflow: &'static str,
        event: &'static str,
        started: u32,
        /// How the run ended; nothing while it is still going.
        ended: Option<&'static str>,
        jobs: Vec<(&'static str, &'static str)>,
    }

    fn run(proof: &Proof, started: u32) -> Run {
        Run {
            workflow: proof.workflow,
            event: "push",
            started,
            ended: Some("success"),
            jobs: proof.jobs.iter().map(|job| (*job, "success")).collect(),
        }
    }

    fn proven() -> Vec<Run> {
        PROOFS.iter().map(|proof| run(proof, 1)).collect()
    }

    /// Asks the gate with a GitHub that has these runs of the commit.
    fn ask_about(runs: &[Run]) -> Vec<String> {
        let ask = |path: &str| -> Result<Value, String> {
            if let Some((_, rest)) = path.split_once("/actions/workflows/") {
                let (workflow, query) = rest.split_once("/runs?").expect("a query");
                assert!(query.contains(&format!("head_sha={COMMIT}")), "{query}");
                let found: Vec<Value> = runs
                    .iter()
                    .enumerate()
                    .filter(|(_, run)| run.workflow == workflow)
                    .map(|(id, run)| {
                        let failed = run.jobs.iter().any(|(_, how)| *how == "failure");
                        let ended = run.ended.map(|how| if failed { "failure" } else { how });
                        json!({
                            "id": id,
                            "event": run.event,
                            "status": if ended.is_some() { "completed" } else { "in_progress" },
                            "conclusion": ended,
                            "run_started_at": format!("2026-01-{:02}T00:00:00Z", run.started),
                            "html_url": format!("run-{id}"),
                        })
                    })
                    .collect();
                return Ok(json!({ "workflow_runs": found }));
            }
            let (_, rest) = path.split_once("/actions/runs/").expect("a known path");
            let id: usize = rest
                .split('/')
                .next()
                .and_then(|id| id.parse().ok())
                .expect("id");
            let jobs: Vec<Value> = runs[id]
                .jobs
                .iter()
                .map(|(name, how)| json!({ "name": name, "conclusion": how }))
                .collect();
            Ok(json!({ "jobs": jobs }))
        };
        refusals(COMMIT, &ask).expect("GitHub answers")
    }

    /// Scenario: release: Proven commit
    #[test]
    fn a_commit_that_passed_every_job_is_not_refused() {
        assert_eq!(ask_about(&proven()), [""; 0]);
    }

    /// Scenario: release: Matrix not green
    #[test]
    fn a_failed_job_refuses_the_release_even_after_an_earlier_green_run() {
        let mut later = run(&PROOFS[1], 2);
        later.jobs[1].1 = "failure";
        let mut runs = proven();
        runs.push(later);
        assert_eq!(
            ask_about(&runs),
            ["platforms.yml: the job `android` ended with failure (run-2)"]
        );
    }

    /// Scenario: release: Workflow that did not run
    #[test]
    fn a_workflow_without_a_run_of_the_commit_refuses_the_release() {
        assert_eq!(
            ask_about(&[run(&PROOFS[0], 1)]),
            ["platforms.yml: no run of this commit"]
        );
    }

    /// Scenario: release: Workflow that did not run
    #[test]
    fn a_run_that_has_not_finished_refuses_the_release() {
        let mut runs = proven();
        runs[0].ended = None;
        assert_eq!(
            ask_about(&runs),
            ["ci.yml: its newest run has not finished (run-0)"]
        );
    }

    /// Scenario: release: Run that failed without a failed job
    #[test]
    fn a_failed_run_refuses_the_release_even_with_every_job_passed() {
        let mut runs = proven();
        runs[1].ended = Some("failure");
        assert_eq!(
            ask_about(&runs),
            ["platforms.yml: its newest run ended with failure (run-1)"]
        );
    }

    /// Scenario: release: Run of only some systems
    #[test]
    fn a_run_without_some_of_its_jobs_refuses_the_release() {
        let mut runs = proven();
        runs[1]
            .jobs
            .retain(|(name, _)| *name != "desktop (macos-26)");
        runs[1].jobs[2].1 = "skipped";
        assert_eq!(
            ask_about(&runs),
            [
                "platforms.yml: the job `ios` ended with skipped (run-1)",
                "platforms.yml: the job `desktop (macos-26)` did not run (run-1)",
            ]
        );
    }

    /// Scenario: release: Run for a pull request
    #[test]
    fn a_run_for_a_pull_request_proves_nothing_about_the_commit() {
        let mut runs = proven();
        runs[0].event = "pull_request";
        assert_eq!(ask_about(&runs), ["ci.yml: no run of this commit"]);
    }

    #[test]
    fn only_a_full_commit_is_asked_about() {
        let never = |path: &str| -> Result<Value, String> { panic!("asked for {path}") };
        assert!(refusals("main", &never).is_err());
    }

    /// Scenario: release: Tag of another version
    #[test]
    fn a_tag_of_another_version_is_refused_with_both() {
        assert_eq!(tag_refusal("v1.2.3", "1.2.3"), None);
        assert_eq!(
            tag_refusal("v1.2.4", "1.2.3"),
            Some("the tag is `v1.2.4`, and the command of this commit is version `1.2.3`, whose tag is `v1.2.3`".to_owned())
        );
    }
}
