//! The nightly run of `platforms.yml`, and what it says about jobs that got no
//! runner. The step that says it is run as the workflow has it, with a stand-in
//! for `gh`.

mod workflow;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use workflow::{parts, read, step};

const WORKFLOW: &str = ".github/workflows/platforms.yml";
const STEP: &str = "Say which jobs got no runner";
const PATH_ASKED: &str = "repos/o/r/actions/runs/7/attempts/2/jobs?per_page=100";

/// The lines of one job, comments and blank lines left out.
fn job(name: &str) -> Vec<String> {
    let text = read(WORKFLOW);
    let title = format!("  {name}:");
    let lines = text.lines().skip_while(|line| *line != title).skip(1);
    lines
        .take_while(|line| line.is_empty() || line.starts_with("    "))
        .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Scenario: release: Night on every system
#[test]
fn the_workflow_runs_every_night_on_every_system_a_run_by_hand_names() {
    let text = read(WORKFLOW);
    let schedule = "\n  schedule:\n    - cron: \"47 3 * * *\"\n";
    assert!(text.contains(schedule), "no nightly schedule");
    let default = text
        .lines()
        .find_map(|line| line.strip_prefix("        default: "))
        .expect("the systems of a run by hand");
    assert_eq!(default, "android ios linux macos windows");
    // A schedule has no inputs. A run by hand keeps its own, also an empty one,
    // which the step refuses.
    let systems = format!(
        "          SYSTEMS: ${{{{ github.event_name == 'schedule' && '{default}' || inputs.systems }}}}"
    );
    assert!(text.lines().any(|line| line == systems), "no `{systems}`");
    assert!(text.contains("::error::Name a system to run on."));
}

/// Scenario: release: Report that changes no result
#[test]
fn the_report_waits_for_every_job_and_may_only_read_the_run() {
    let expected = [
        "    runs-on: ubuntu-24.04",
        "    needs: [project, android, ios, desktop]",
        "    if: always()",
        "    timeout-minutes: 5",
        "    permissions:",
        "      actions: read",
        "    env:",
        "      GH_TOKEN: ${{ github.token }}",
        "    steps:",
        "      - name: Say which jobs got no runner",
        "        if: contains(needs.*.result, 'failure') || contains(needs.*.result, 'cancelled')",
        "        run: |",
    ];
    let lines = job("runners");
    assert_eq!(lines[..expected.len()], expected);
    // One step, and nothing after its script.
    let script = &lines[expected.len()..];
    assert!(script.iter().all(|line| line.starts_with("          ")));
    let text = read(WORKFLOW);
    // It would let a job that did not pass end a run green.
    assert!(!text.contains("continue-on-error"));
    let others: Vec<&str> = text
        .lines()
        .skip_while(|line| *line != "jobs:")
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .filter_map(|line| line.trim().strip_suffix(':'))
        .filter(|name| !name.starts_with('#') && *name != "runners")
        .collect();
    assert_eq!(others, ["project", "android", "ios", "desktop"]);
}

/// The `bash` of Git on Windows: the one Windows finds by itself belongs to
/// another system.
fn bash() -> PathBuf {
    if !cfg!(windows) {
        return "bash".into();
    }
    let git = Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git");
    let of_git = String::from_utf8(git.stdout).expect("a path");
    let home = Path::new(of_git.trim()).ancestors().nth(3).expect("Git");
    home.join("bin/bash.exe")
}

struct Said {
    log: String,
    summary: String,
}

/// Runs the step in the attempt 2 of a run whose jobs `gh` answers with.
fn report(jobs: &str) -> Said {
    let directory = tempfile::tempdir().expect("a directory");
    let temp = directory.path();
    // Not the file the step writes the answer to.
    fs::write(temp.join("answer"), format!("{{\"jobs\":[{jobs}]}}")).expect("jobs");
    let gh =
        format!("#!/usr/bin/env bash\n[ \"$*\" = \"api {PATH_ASKED}\" ] || exit 9\ncat answer\n");
    fs::write(temp.join("gh"), gh).expect("gh");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let program = fs::Permissions::from_mode(0o755);
        fs::set_permissions(temp.join("gh"), program).expect("a program");
    }
    let (_, script) = parts(&step_of_the_report());
    fs::write(temp.join("step.sh"), script).expect("the step");
    let mut path = OsString::from(temp);
    path.push(if cfg!(windows) { ";" } else { ":" });
    path.push(std::env::var_os("PATH").expect("PATH"));
    let output = Command::new(bash())
        // As GitHub runs a step without a shell of its own.
        .args(["-e", "step.sh"])
        .current_dir(temp)
        .env("PATH", path)
        .env("RUNNER_TEMP", ".")
        .env("GITHUB_STEP_SUMMARY", "summary.md")
        .env("GITHUB_REPOSITORY", "o/r")
        .env("GITHUB_RUN_ID", "7")
        .env("GITHUB_RUN_ATTEMPT", "2")
        .output()
        .expect("bash");
    let mut log = String::from_utf8_lossy(&output.stdout).into_owned();
    log.push_str(&String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "{log}");
    let summary = fs::read_to_string(temp.join("summary.md")).unwrap_or_default();
    Said { log, summary }
}

fn step_of_the_report() -> Vec<String> {
    step(&read(WORKFLOW), STEP)
}

fn ended(name: &str, conclusion: &str, runner: &str) -> String {
    format!("{{\"name\":\"{name}\",\"conclusion\":{conclusion},\"runner_id\":{runner}}}")
}

/// Scenario: release: Job without a runner
#[test]
fn a_job_without_a_runner_is_named_as_not_tested_and_not_as_a_failure() {
    let said = report(
        &[
            ended("project", "\"success\"", "1"),
            ended("ios", "\"cancelled\"", "0"),
            ended("desktop (macos-26)", "\"failure\"", "null"),
            // Not chosen, so it never needed a runner.
            ended("android", "\"skipped\"", "null"),
            // The report itself, which has not ended.
            ended("runners", "null", "4"),
        ]
        .join(","),
    );
    for name in ["ios", "desktop (macos-26)"] {
        let warning = format!(
            "::warning::No runner for {name}: not tested. This is no fault of the code, and no pass."
        );
        assert!(said.log.contains(&warning), "{}", said.log);
        assert!(
            said.summary.contains(&format!("- {name}\n")),
            "{}",
            said.summary
        );
    }
    for part in [
        "## Not tested: no runner",
        "no fault of the code",
        "no pass",
        "gh run rerun 7 --failed",
    ] {
        assert!(
            said.summary.contains(part),
            "no `{part}` in {}",
            said.summary
        );
    }
    for part in ["Failed on a runner", "android", "runners", "project"] {
        assert!(!said.summary.contains(part), "`{part}` in {}", said.summary);
    }
}

/// Scenario: release: Job that failed on a runner
#[test]
fn a_job_that_failed_on_a_runner_is_named_as_a_failure() {
    let said = report(
        &[
            ended("android", "\"failure\"", "12"),
            ended("ios", "\"success\"", "13"),
        ]
        .join(","),
    );
    assert!(
        said.summary.contains("## Failed on a runner"),
        "{}",
        said.summary
    );
    assert!(said.summary.contains("- android\n"), "{}", said.summary);
    for part in ["Not tested: no runner", "- ios", "gh run rerun"] {
        assert!(!said.summary.contains(part), "`{part}` in {}", said.summary);
    }
    assert!(!said.log.contains("::warning::"), "{}", said.log);
}

/// Scenario: release: Job cancelled on a runner
#[test]
fn a_job_cancelled_on_a_runner_is_not_named_as_a_failure() {
    let said = report(&ended("android", "\"cancelled\"", "12"));
    let cancelled = "## Cancelled before the end";
    assert!(said.summary.contains(cancelled), "{}", said.summary);
    assert!(said.summary.contains("- android\n"), "{}", said.summary);
    assert!(said.summary.contains("no pass"), "{}", said.summary);
    for part in [
        "Failed on a runner",
        "Not tested: no runner",
        "gh run rerun",
    ] {
        assert!(!said.summary.contains(part), "`{part}` in {}", said.summary);
    }
    assert!(!said.log.contains("::warning::"), "{}", said.log);
}

/// Scenario: release: Job that failed on a runner
#[test]
fn every_way_of_not_passing_on_a_runner_is_listed() {
    let conclusions = [
        "failure",
        "timed_out",
        "action_required",
        "stale",
        "startup_failure",
    ];
    let jobs: Vec<String> = conclusions
        .iter()
        .map(|conclusion| ended(conclusion, &format!("\"{conclusion}\""), "12"))
        .chain([ended("skipped", "\"skipped\"", "12")])
        .collect();
    let said = report(&jobs.join(","));
    for name in conclusions {
        let line = format!("- {name}\n");
        assert!(said.summary.contains(&line), "{}", said.summary);
    }
    assert!(!said.summary.contains("- skipped"), "{}", said.summary);
}

/// Scenario: release: Job without a runner
#[test]
fn a_project_without_a_runner_says_that_nothing_else_was_tried() {
    let said = report(
        &[
            ended("project", "\"cancelled\"", "0"),
            ended("android", "\"skipped\"", "null"),
        ]
        .join(","),
    );
    let part = "Nothing that needs `project` ran either.";
    assert!(said.summary.contains(part), "{}", said.summary);
}
