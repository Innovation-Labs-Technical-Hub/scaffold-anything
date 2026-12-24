//! What `release.yml` has to keep for the promises of a release, and what the
//! gate has to know about the workflows that prove a commit.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::archive::{self, TARGETS};
use super::collect::{SUMS, project_file};
use super::gate::PROOFS;
use super::page::{CHECKS, NOTES, RUNS};

fn read(workflow: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../.github/workflows")
        .join(workflow);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{workflow}: {error}"))
}

/// The jobs of a workflow by their key, each with its lines.
fn jobs(workflow: &str) -> BTreeMap<String, String> {
    let mut jobs: BTreeMap<String, String> = BTreeMap::new();
    let mut job = None;
    for line in workflow.lines().skip_while(|line| *line != "jobs:").skip(1) {
        let key = line.strip_prefix("  ").and_then(|l| l.strip_suffix(':'));
        match key {
            Some(key) if !key.starts_with([' ', '#']) => job = Some(key.to_owned()),
            _ => {
                if let Some(job) = &job {
                    let lines = jobs.entry(job.clone()).or_default();
                    lines.push_str(line);
                    lines.push('\n');
                }
            }
        }
    }
    jobs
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
        if of_the_workflow.remove("desktop") {
            of_the_workflow.extend(desktops);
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
