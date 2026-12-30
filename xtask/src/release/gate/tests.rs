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

/// A catalog in which these platforms are held back.
fn catalog(held: &[&str]) -> String {
    ["backend", "web", "mobile", "desktop"]
        .map(|value| {
            let reason = if held.contains(&value) {
                "held_back = \"not proven\"\n"
            } else {
                ""
            };
            format!("[[option]]\nquestion = \"platforms\"\nvalue = \"{value}\"\n{reason}")
        })
        .join("")
}

/// Asks the gate about a commit that offers every platform.
fn ask_about(runs: &[Run]) -> Vec<String> {
    ask_with(&[], runs)
}

/// Asks the gate with a GitHub that has these runs of the commit, whose
/// catalog holds these platforms back.
fn ask_with(held: &[&str], runs: &[Run]) -> Vec<String> {
    ask_of(held, runs, &[("docs/pages/index.md", "What scaffold is")])
}

/// Asks the gate about a proven commit with these files.
fn ask_with_files(files: &[(&str, &str)]) -> Vec<String> {
    ask_of(&[], &proven(), files)
}

fn ask_of(held: &[&str], runs: &[Run], files: &[(&str, &str)]) -> Vec<String> {
    let file = |path: &str| -> Result<String, String> {
        match path {
            "catalog/options.toml" => Ok(catalog(held)),
            ".github/workflows/platforms.yml" => {
                Ok(include_str!("../../../../.github/workflows/platforms.yml").to_owned())
            }
            _ => files
                .iter()
                .find(|(name, _)| *name == path)
                .map(|(_, text)| (*text).to_owned())
                .ok_or_else(|| format!("asked for {path}")),
        }
    };
    let ask = |path: &str| -> Result<Value, String> {
        if let Some((_, rest)) = path.split_once("/git/trees/") {
            assert_eq!(rest, format!("{COMMIT}?recursive=1"));
            let tree: Vec<Value> = files
                .iter()
                .map(|(name, _)| json!({ "path": name, "type": "blob" }))
                .collect();
            return Ok(json!({ "tree": tree, "truncated": false }));
        }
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
    judge(COMMIT, &ask, &file).expect("GitHub answers").refusals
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

/// The run of the apps with these jobs ended this way.
fn apps_run(changed: &[(&str, &'static str)]) -> Vec<Run> {
    let mut runs = proven();
    for (job, how) in changed {
        let at = runs[1].jobs.iter().position(|(name, _)| name == job);
        let at = at.expect("a job");
        if *how == "missing" {
            runs[1].jobs.remove(at);
        } else {
            runs[1].jobs[at].1 = how;
            runs[1].ended = Some("failure");
        }
    }
    runs
}

/// Scenario: release: Held-back app that failed
#[test]
fn what_proves_only_held_back_apps_does_not_refuse_the_release() {
    let held = ["mobile", "desktop"];
    let red = apps_run(&[
        ("android", "failure"),
        ("ios", "cancelled"),
        ("desktop (macos-26)", "missing"),
    ]);
    assert_eq!(ask_with(&held, &red), [""; 0]);
    // Nothing of that workflow counts, so it need not have run at all.
    assert_eq!(ask_with(&held, &[run(&PROOFS[0], 1)]), [""; 0]);
}

/// Scenario: release: Held-back app that failed
#[test]
fn ci_counts_in_full_whatever_is_held_back() {
    let mut runs = proven();
    runs[0].jobs[1].1 = "failure";
    assert_eq!(
        ask_with(&["mobile", "desktop"], &runs),
        ["ci.yml: the job `first-project` ended with failure (run-0)"]
    );
}

/// Scenario: release: Option that becomes offered
#[test]
fn a_job_of_an_offered_app_that_failed_or_is_missing_refuses_the_release() {
    let red = apps_run(&[
        ("android", "failure"),
        ("ios", "missing"),
        ("desktop (macos-26)", "failure"),
    ]);
    // With the mobile app offered and the desktop app held back.
    assert_eq!(
        ask_with(&["desktop"], &red),
        [
            "platforms.yml: the job `android` ended with failure (run-1)",
            "platforms.yml: the job `ios` did not run (run-1)",
        ]
    );
    // The other way round.
    assert_eq!(
        ask_with(&["mobile"], &red),
        ["platforms.yml: the job `desktop (macos-26)` ended with failure (run-1)"]
    );
    assert_eq!(
        ask_with(&["desktop"], &[run(&PROOFS[0], 1)]),
        ["platforms.yml: no run of this commit"]
    );
}

/// Scenario: release: Option that becomes offered
#[test]
fn the_project_every_app_job_starts_from_counts_with_any_of_them() {
    let red = apps_run(&[("project", "failure")]);
    assert_eq!(
        ask_with(&["desktop"], &red),
        ["platforms.yml: the job `project` ended with failure (run-1)"]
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

/// Scenario: release: Report that changes no result
#[test]
fn a_job_without_a_runner_refuses_the_release_even_when_the_run_has_named_it() {
    let mut runs = apps_run(&[("ios", "cancelled")]);
    runs[1].jobs.push(("runners", "success"));
    assert_eq!(
        ask_about(&runs),
        ["platforms.yml: the job `ios` ended with cancelled (run-1)"]
    );
}

/// Scenario: release: Run for a pull request
#[test]
fn a_run_for_a_pull_request_proves_nothing_about_the_commit() {
    let mut runs = proven();
    runs[0].event = "pull_request";
    assert_eq!(ask_about(&runs), ["ci.yml: no run of this commit"]);
}

/// Scenario: release: Page about something that is not released
#[test]
fn a_note_about_the_next_release_refuses_the_release_and_names_the_page() {
    assert_eq!(
        ask_with_files(&[
            ("docs/pages/index.md", "**Not released yet:** a question."),
            ("docs/pages/guides/work.md", "It is released."),
            ("docs/pages/words.mdx", "NOT released yet"),
        ]),
        [
            "docs/pages/index.md: still says `not released yet`",
            "docs/pages/words.mdx: still says `not released yet`",
        ]
    );
}

#[test]
fn only_a_full_commit_is_asked_about() {
    let never = |path: &str| -> Result<Value, String> { panic!("asked for {path}") };
    let never_read = |path: &str| -> Result<String, String> { panic!("read {path}") };
    assert!(judge("main", &never, &never_read).is_err());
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
