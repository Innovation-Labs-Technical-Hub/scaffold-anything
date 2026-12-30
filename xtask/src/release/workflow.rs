//! What `release.yml` has to keep for the promises of a release, and what the
//! gate has to know about the workflows that prove a commit.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::json;

use super::archive::{self, TARGETS};
use super::collect::{SUMS, project_file};
use super::counted::{REPORT, jobs};
use super::gate::{PROOFS, judge};
use super::page::{CHECKS, NOTES, RUNS};

fn read(workflow: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../.github/workflows")
        .join(workflow);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{workflow}: {error}"))
}

/// Scenario: release: Run of only some systems
#[test]
fn the_gate_expects_every_job_of_the_workflows_that_prove_a_commit() {
    for proof in PROOFS {
        let workflow = read(proof.workflow);
        // The desktop job runs once for each system the workflow can name.
        let desktops = workflow.lines().filter_map(|line| {
            let (_, label) = line.split_once("desktops+=('\"")?;
            label.split_once('"').map(|(label, _)| label)
        });
        let desktops: Vec<String> = desktops.map(|l| format!("desktop ({l})")).collect();
        let mut of_the_workflow: BTreeSet<String> = jobs(&workflow).into_keys().collect();
        // Proves nothing, so the gate does not expect it. It still refuses a
        // run in which it did not pass, as every job that counts.
        of_the_workflow.remove(REPORT);
        if of_the_workflow.remove("desktop") {
            of_the_workflow.extend(desktops);
        }
        // Another job with a matrix lists its systems in one line.
        for (job, lines) in jobs(&workflow) {
            let listed = lines
                .lines()
                .find_map(|line| line.trim().strip_prefix("system: ["));
            if let Some(listed) = listed.and_then(|l| l.strip_suffix(']')) {
                of_the_workflow.remove(&job);
                of_the_workflow.extend(listed.split(", ").map(|s| format!("{job} ({s})")));
            }
        }
        let expected: BTreeSet<String> = proof.jobs.iter().map(ToString::to_string).collect();
        assert_eq!(expected, of_the_workflow, "{}", proof.workflow);
    }
}

/// The gate takes the newest run of a commit, so a merge must not cancel the
/// nightly run of the commit before it.
#[test]
fn a_push_and_the_nightly_run_do_not_cancel_each_other() {
    let workflow = read("ci.yml");
    let group = "\n  group: ci-${{ github.event_name }}-${{ github.ref }}\n";
    assert!(workflow.contains(group), "ci.yml has another group");
}

/// Scenario: release: Matrix not green
#[test]
fn nothing_is_published_unless_the_gate_passed() {
    let workflow = read("release.yml");
    let jobs = jobs(&workflow);
    for (job, needs) in [
        ("build", "gate"),
        ("collect", "build"),
        ("verify", "collect"),
        ("publish", "verify"),
    ] {
        let line = format!("    needs: {needs}\n");
        assert!(jobs[job].contains(&line), "{job} does not wait for {needs}");
    }
    // The whole step, to its blank line: a changed condition or anything added
    // to the command, such as `|| true`, would let a refusal pass.
    let refusing = "      - name: Refuse a commit that CI did not prove
        if: github.event_name == 'push'
        run: cargo xtask release gate \"$(git rev-parse HEAD)\" \"${GITHUB_REF_NAME}\"

";
    assert!(jobs["gate"].contains(refusing), "the gate step changed");
    // Each of these would let a job run after one before it failed.
    for part in ["always()", "failure()", "cancelled()", "continue-on-error"] {
        assert!(!workflow.contains(part), "release.yml has `{part}`");
    }
    let creating: Vec<&String> = jobs
        .iter()
        .filter(|(_, lines)| lines.contains("contents: write"))
        .map(|(job, _)| job)
        .collect();
    assert_eq!(creating, ["publish"]);
    let only_on_a_tag =
        "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')\n";
    assert!(jobs["publish"].contains(only_on_a_tag));
}

/// Scenario: release: Download and check
#[test]
fn each_archive_is_built_and_then_checked_as_the_page_says() {
    let workflow = read("release.yml");
    let jobs = jobs(&workflow);
    for job in ["build", "verify"] {
        let built: BTreeSet<&str> = jobs[job]
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- target: "))
            .collect();
        assert_eq!(built, BTreeSet::from(TARGETS), "{job}");
    }
    for (_, command) in CHECKS {
        let command = command.replace("FILE", "$archive");
        assert!(
            jobs["verify"].contains(&command),
            "verify does not run `{command}`"
        );
    }
    for (_, unpack, run) in RUNS {
        for command in [unpack, run] {
            let command = command.replace("NAME", "$name");
            assert!(
                jobs["verify"].contains(&command),
                "verify does not run `{command}`"
            );
        }
    }
}

/// Scenario: release: Prerelease with provenance
#[test]
fn every_file_is_attested_before_the_release_is_created() {
    let jobs = jobs(&read("release.yml"));
    let publish = &jobs["publish"];
    let attested = format!(
        "          subject-path: |
            dist/scaffold-*
            dist/{SUMS}
"
    );
    assert!(publish.contains("uses: actions/attest-build-provenance@"));
    let attest = publish.find(&attested).expect("an attestation");
    // The whole step, to the end of the file: every flag is fixed here, and the
    // files are the attested ones.
    let creating = format!(
        "      - name: Create the prerelease
        run: gh release create \"$GITHUB_REF_NAME\" --prerelease --verify-tag \
         --title \"scaffold $GITHUB_REF_NAME\" --notes-file dist/{NOTES} dist/scaffold-* dist/{SUMS}
"
    );
    assert!(publish.ends_with(&creating), "the release step changed");
    assert!(attest < publish.len() - creating.len());
    // Without a checkout, `gh` learns the repository from here.
    assert!(publish.contains("      GH_REPO: ${{ github.repository }}\n"));
    for part in ["id-token: write", "attestations: write"] {
        assert!(publish.contains(part), "publish has no `{part}`");
    }
}

/// Scenario: release: Prerelease with provenance
#[test]
fn the_pattern_of_the_release_takes_the_archives_and_the_bills_only() {
    for target in TARGETS {
        assert!(archive::name(target, "1.0.0").1.starts_with("scaffold-"));
        assert!(archive::bill(target, "1.0.0").starts_with("scaffold-"));
        assert!(!project_file(target).starts_with("scaffold-"));
    }
}

/// Scenario: release: Publishing without building
#[test]
fn the_job_that_may_create_a_release_compiles_nothing() {
    let jobs = jobs(&read("release.yml"));
    for part in ["cargo", "rustup", "actions/checkout"] {
        assert!(!jobs["publish"].contains(part), "publish has `{part}`");
    }
}

/// Scenario: documentation-site: A publication that did not succeed
#[test]
fn the_release_reads_nothing_of_the_publication_of_the_site() {
    const PAGE: &str = "docs/pages/index.md";
    // Everything the gate asks GitHub about a commit that passed. A publication
    // is a run of another workflow, so none of these names it.
    let asked = RefCell::new(Vec::new());
    let ask = |path: &str| {
        asked.borrow_mut().push(path.to_owned());
        if path.contains("/actions/workflows/") {
            let id = if path.contains("/ci.yml/") { 0 } else { 1 };
            return Ok(json!({ "workflow_runs": [{
                "id": id, "event": "push", "status": "completed", "conclusion": "success",
            }] }));
        }
        if path.contains("/git/trees/") {
            return Ok(json!({ "tree": [{ "path": PAGE }], "truncated": false }));
        }
        let proof = usize::from(path.contains("/runs/1/"));
        let jobs: Vec<_> = PROOFS[proof]
            .jobs
            .iter()
            .map(|job| json!({ "name": job, "conclusion": "success" }))
            .collect();
        Ok(json!({ "jobs": jobs }))
    };
    let file = |path: &str| {
        if path == PAGE {
            return Ok("What scaffold is".to_owned());
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
        fs::read_to_string(path).map_err(|error| error.to_string())
    };
    let verdict = judge(&"a".repeat(40), &ask, &file).expect("a verdict");
    assert_eq!(verdict.refusals, Vec::<String>::new());
    let asked = asked.into_inner();
    assert_ne!(asked.len(), 0, "the gate asked nothing");
    for path in asked {
        let of_the_proofs = PROOFS
            .iter()
            .any(|proof| path.contains(&format!("/workflows/{}/runs?", proof.workflow)))
            || path.contains("/runs/0/jobs?")
            || path.contains("/runs/1/jobs?");
        // The names of the files in the commit say nothing about a publication.
        let of_commit = path.contains("/git/trees/");
        assert!(of_the_proofs || of_commit, "the gate asks for {path}");
    }
    // The release waits for no other workflow, and `ci` publishes nothing.
    assert!(!read("release.yml").contains("workflow_run"));
    for part in ["deploy-pages", "pages: write"] {
        assert!(!read("ci.yml").contains(part), "ci.yml has `{part}`");
    }
}
