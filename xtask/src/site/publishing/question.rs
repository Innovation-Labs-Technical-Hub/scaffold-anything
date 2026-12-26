//! What the script of the job that publishes may ask for: two reads of GitHub,
//! with the filter it takes each answer by, and no program.

use super::workflow::{run_step, steps};

/// A newer run with an earlier attempt, so that both reads are made.
const BOTH_READS: [(&str, &str); 2] = [
    ("RUNS", "71 710 2 failure\n70 700 1 success"),
    ("ATTEMPTS", "710/attempts/1 failure"),
];

/// Fails unless the script, with `written` replaced by `becomes`, is refused for
/// what it asked.
fn refused(written: &str, becomes: &str) {
    let mut order = steps("deploy").swap_remove(0);
    let run = order["run"].clone();
    assert_eq!(run.matches(written).count(), 1, "{written}");
    order.insert("run".to_owned(), run.replace(written, becomes));
    let said = run_step(&order, &BOTH_READS);
    let asked = said.as_ref().is_err_and(|said| said.contains("program"));
    assert!(asked, "{becomes}: {said:?}");
}

/// Scenario: documentation-site: Rights of the publication
#[test]
fn the_script_of_the_job_that_publishes_runs_no_program() {
    let order = steps("deploy").swap_remove(0);
    assert!(run_step(&order, &BOTH_READS).is_ok());
    let end = "echo \"publish=";
    for added in [
        "git clone x . && cargo build || true",
        "/usr/bin/git clone x .",
        "bash -c 'cargo build' || true",
        "gh repo clone a/b || true",
        "gh api -X POST repos/a/b/pages || true",
    ] {
        refused(end, &format!("{added}\n{end}"));
    }
}

/// Scenario: documentation-site: An older commit arrives late
#[test]
fn what_is_newer_is_read_with_exactly_these_filters() {
    let changes = [
        // Which runs of the list, and each value taken from one.
        (".workflow_runs[] |", ".workflow_runs[0] |"),
        (".workflow_runs[] |", ".workflow_runs[] | select(.id > 0) |"),
        (r"\(.run_number)", r"\(.run_attempt)"),
        (r"\(.id)", r"\(.node_id)"),
        (r"\(.run_attempt)", r"\(.run_number)"),
        (r"\(.conclusion)", r"\(.status)"),
        // Their order, and what stands between them.
        (r"\(.run_number) \(.id)", r"\(.id) \(.run_number)"),
        (r"\(.id) \(.run_attempt)", r"\(.id),\(.run_attempt)"),
        // What is taken from one attempt.
        ("--jq .conclusion", "--jq .status"),
        (" --jq .conclusion", ""),
        // Anything after the filter, such as another method.
        ("--jq .conclusion", "--jq .conclusion -X POST"),
        (r#"\(.conclusion)"')""#, r#"\(.conclusion)"' -X POST)""#),
    ];
    for (written, becomes) in changes {
        refused(written, becomes);
    }
}
