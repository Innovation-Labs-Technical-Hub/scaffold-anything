//! What the workflow that publishes the site has to keep: when it publishes,
//! what may write, and that older content never replaces newer.

mod workflow;

use std::collections::BTreeMap;

use workflow::{FILE, entries, evaluated, holds, jobs, push_to_main, read, run_step, shape, steps};

/// The jobs a run of the workflow starts, as far as their conditions say.
fn started(event: &BTreeMap<String, String>) -> Vec<String> {
    let jobs = jobs();
    let runs = |job: &str| {
        jobs[job]
            .get("if")
            .is_none_or(|condition| holds(condition, event))
    };
    let mut started = Vec::new();
    if runs("build") {
        started.push("build".to_owned());
        assert_eq!(jobs["deploy"]["needs"], "build");
        if runs("deploy") {
            started.push("deploy".to_owned());
        }
    }
    started
}

/// Scenario: documentation-site: Push to main that passed
#[test]
fn a_push_to_main_that_passed_is_built_from_its_commit_and_published() {
    let triggers = entries(&entries(&read(FILE))["on"]);
    assert_eq!(triggers.keys().collect::<Vec<_>>(), ["workflow_run"]);
    let run = entries(&triggers["workflow_run"]);
    let expected = [
        ("branches", "[main]"),
        ("types", "[completed]"),
        ("workflows", "[ci]"),
    ];
    let expected: BTreeMap<String, String> = expected
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    assert_eq!(run, expected);
    assert_eq!(entries(&read("ci.yml"))["name"], "ci");

    let event = push_to_main();
    assert_eq!(started(&event), ["build", "deploy"]);
    let build = steps("build");
    let checkout = entries(&build[0]["with"]);
    let commit = evaluated(&checkout["ref"], &event);
    assert_eq!(commit, event["github.event.workflow_run.head_sha"]);
    let run: Vec<&String> = build.iter().filter_map(|step| step.get("run")).collect();
    assert_eq!(
        run,
        [
            "rustup toolchain install",
            "npm ci --ignore-scripts --prefix docs",
            "cargo xtask docs"
        ]
    );
    let handed = build.last().expect("a step");
    assert_eq!(entries(&handed["with"])["path"], "docs/dist");
}

/// The `with` of the step of a job that uses an action.
fn options(job: &str, action: &str) -> BTreeMap<String, String> {
    let step = steps(job).into_iter().find(|step| {
        let used = step.get("uses");
        used.is_some_and(|used| used.starts_with(action))
    });
    entries(step.expect(action).get("with").map_or("", String::as_str))
}

/// Scenario: documentation-site: A publication run again
#[test]
fn a_publication_run_again_finds_the_one_site_it_built_last() {
    let upload = options("build", "actions/upload-pages-artifact@");
    let deploy = options("deploy", "actions/deploy-pages@");
    let outputs = entries(jobs()["build"].get("outputs").map_or("", String::as_str));
    let mut context = push_to_main();
    // A run keeps what each attempt handed over, and both actions fall back on
    // this name.
    let named = |with: &BTreeMap<String, String>, option: &str| {
        let name = with.get(option).map_or("github-pages", String::as_str);
        name.to_owned()
    };
    let mut kept: Vec<String> = Vec::new();
    // All of the run again builds; only the job that publishes does not.
    for (attempt, builds) in [("1", true), ("2", true), ("3", false), ("4", true)] {
        context.insert("github.run_attempt".to_owned(), attempt.to_owned());
        if builds {
            kept.push(evaluated(&named(&upload, "name"), &context));
            for (output, value) in &outputs {
                let value = evaluated(value, &context);
                context.insert(format!("needs.build.outputs.{output}"), value);
            }
        }
        let asked = evaluated(&named(&deploy, "artifact_name"), &context);
        let found = kept.iter().filter(|name| **name == asked).count();
        assert_eq!(found, 1, "attempt {attempt}: {asked} among {kept:?}");
        assert_eq!(Some(&asked), kept.last(), "attempt {attempt}");
    }
}

/// Scenario: documentation-site: Run that publishes nothing
#[test]
fn no_other_run_of_ci_publishes() {
    let other = |changes: &[(&str, &str)]| {
        let mut event = push_to_main();
        for (name, value) in changes {
            let name = format!("github.event.workflow_run.{name}");
            event.insert(name, (*value).to_owned());
        }
        event
    };
    // Each but the last differs in one thing, so that each check is needed.
    let runs: [&[(&str, &str)]; 9] = [
        &[("event", "pull_request")],
        &[("event", "schedule")],
        &[("head_branch", "feature")],
        &[("head_branch", "v0.0.3")],
        &[("head_repository.full_name", "fork/name")],
        &[("conclusion", "failure")],
        &[("conclusion", "cancelled")],
        &[("conclusion", "skipped")],
        &[
            ("event", "pull_request"),
            ("head_repository.full_name", "fork/name"),
        ],
    ];
    for changes in runs {
        assert_eq!(
            started(&other(changes)),
            Vec::<String>::new(),
            "{changes:?}"
        );
    }
}

/// The whole workflow, as `shape` says it.
const SHAPE: &str = "\
env.ASTRO_TELEMETRY_DISABLED = 1
env.CARGO_TERM_COLOR = never
env.DO_NOT_TRACK = 1
jobs.build.if
jobs.build.outputs.artifact = github-pages-${{ github.run_attempt }}
jobs.build.runs-on = ubuntu-24.04
jobs.build.steps.0.name
jobs.build.steps.0.uses = actions/checkout
jobs.build.steps.0.with.persist-credentials = false
jobs.build.steps.0.with.ref = ${{ github.event.workflow_run.head_sha }}
jobs.build.steps.1.name
jobs.build.steps.1.run = rustup toolchain install
jobs.build.steps.2.name
jobs.build.steps.2.uses = actions/setup-node
jobs.build.steps.2.with.node-version = 24
jobs.build.steps.2.with.package-manager-cache = false
jobs.build.steps.3.name
jobs.build.steps.3.run = npm ci --ignore-scripts --prefix docs
jobs.build.steps.4.name
jobs.build.steps.4.run = cargo xtask docs
jobs.build.steps.5.name
jobs.build.steps.5.uses = actions/upload-pages-artifact
jobs.build.steps.5.with.name = github-pages-${{ github.run_attempt }}
jobs.build.steps.5.with.path = docs/dist
jobs.build.timeout-minutes
jobs.deploy.concurrency.cancel-in-progress = false
jobs.deploy.concurrency.group = publish-docs
jobs.deploy.concurrency.queue = max
jobs.deploy.environment.name = github-pages
jobs.deploy.needs = build
jobs.deploy.permissions.actions = read
jobs.deploy.permissions.id-token = write
jobs.deploy.permissions.pages = write
jobs.deploy.runs-on = ubuntu-24.04
jobs.deploy.steps.0.env.GH_TOKEN = ${{ github.token }}
jobs.deploy.steps.0.env.THIS_RUN = ${{ github.event.workflow_run.run_number }}
jobs.deploy.steps.0.id = order
jobs.deploy.steps.0.name
jobs.deploy.steps.0.run
jobs.deploy.steps.0.shell = bash
jobs.deploy.steps.1.if
jobs.deploy.steps.1.name
jobs.deploy.steps.1.uses = actions/deploy-pages
jobs.deploy.steps.1.with.artifact_name = ${{ needs.build.outputs.artifact }}
jobs.deploy.timeout-minutes
name = publish-docs
on.workflow_run.branches = [main]
on.workflow_run.types = [completed]
on.workflow_run.workflows = [ci]
permissions.contents = read";

/// Scenario: documentation-site: Rights of the publication
#[test]
fn only_the_job_that_publishes_may_write_and_it_runs_nothing_of_the_repository() {
    let text = read(FILE);
    // Without a checkout there is no file of the repository to run, each action
    // is pinned by its commit, and no job, step, key or right is there besides.
    assert_eq!(shape(&text), SHAPE.lines().collect::<Vec<_>>());
    assert!(!text.contains("secrets."), "{FILE} names a secret");
}

/// Scenario: documentation-site: Rights of the publication
#[test]
fn whatever_is_added_to_the_workflow_is_noticed() {
    let text = read(FILE);
    // What stands in the workflow once, and what it becomes with an addition.
    let publish = "      - name: Publish the site\n";
    let asked_for = "          artifact_name: ${{ needs.build.outputs.artifact }}\n";
    let additions = [
        (asked_for, "%          preview: true\n"),
        (publish, "      - run: git clone x . && cargo build\n%"),
        (publish, "      - uses: actions/checkout@v7\n%"),
        ("\njobs:\n", "%  more:\n    permissions: write-all\n"),
        ("\njobs:\n", "\ndefaults:\n  run:\n    shell: sh%"),
        ("\nenv:\n", "%  BASH_ENV: ./run.sh\n"),
        ("    needs: build\n", "%    container: alpine\n"),
        (
            "    needs: build\n",
            "%    services:\n      a:\n        image: b\n",
        ),
        ("  build:\n", "%    permissions: write-all\n"),
        ("      pages: write\n", "%      contents: write\n"),
        (
            "permissions:\n  contents: read\n",
            "permissions: write-all\n",
        ),
        ("        shell: bash\n", "%        working-directory: x\n"),
        (
            "          path: docs/dist\n",
            "%          include-hidden-files: true\n",
        ),
        (
            "          persist-credentials: false\n",
            "%          repository: a/b\n",
        ),
    ];
    for (once, becomes) in additions {
        assert_eq!(text.matches(once).count(), 1, "{once:?}");
        let changed = text.replace(once, &becomes.replace('%', once));
        assert_ne!(shape(&changed), shape(&text), "{changed}");
    }
}

/// Scenario: documentation-site: Rights of the publication
#[test]
fn the_script_of_the_job_that_publishes_runs_no_program() {
    let order = steps("deploy").swap_remove(0);
    let answers = [("RUNS", "70 700 1 success"), ("ATTEMPTS", "")];
    assert!(run_step(&order, &answers).is_ok());
    for added in [
        "git clone x . && cargo build || true",
        "/usr/bin/git clone x .",
        "bash -c 'cargo build' || true",
        "gh repo clone a/b || true",
        "gh api -X POST repos/a/b/pages || true",
    ] {
        let mut changed = order.clone();
        changed.insert("run".to_owned(), format!("{}\n{added}", order["run"]));
        let said = run_step(&changed, &answers);
        let refused = said.as_ref().is_err_and(|said| said.contains("program"));
        assert!(refused, "{added}: {said:?}");
    }
}

/// Scenario: documentation-site: Pages is not switched on
#[test]
fn only_the_job_that_publishes_needs_the_site_to_exist() {
    assert!(!jobs()["build"].contains_key("environment"));
    for step in steps("build") {
        for needs_pages in ["actions/configure-pages", "actions/deploy-pages"] {
            let action = step.get("uses");
            let found = action.is_some_and(|action| action.starts_with(needs_pages));
            assert!(!found, "the build uses {needs_pages}");
        }
    }
}

/// Whether the run of `ci` numbered 70 is published, when GitHub lists `runs`
/// as `number id attempts conclusion` and knows the `attempts` of them.
fn published(runs: &str, attempts: &str) -> Result<bool, String> {
    asked(&[("RUNS", runs), ("ATTEMPTS", attempts)])
}

fn asked(answers: &[(&str, &str)]) -> Result<bool, String> {
    let steps = steps("deploy");
    let order = steps
        .iter()
        .position(|step| step.get("id").is_some_and(|id| id == "order"));
    let publish = steps.iter().position(|step| {
        let used = step.get("uses");
        used.is_some_and(|used| used.starts_with("actions/deploy-pages@"))
    });
    let (order, publish) = (order.expect("the question"), publish.expect("the deploy"));
    assert!(order < publish, "published before the question");
    let outputs = run_step(&steps[order], answers)?;
    let context = outputs
        .into_iter()
        .map(|(name, value)| (format!("steps.order.outputs.{name}"), value))
        .collect();
    let condition = steps[publish].get("if");
    Ok(condition.is_none_or(|condition| holds(condition, &context)))
}

/// Scenario: documentation-site: An older commit arrives late
#[test]
fn nothing_is_published_once_ci_passed_on_a_newer_commit() {
    let newer = "72 720 1 success\n70 700 1 success";
    assert_eq!(published(newer, ""), Ok(false));
    let behind_a_failure = "72 720 1 failure\n71 710 1 success\n70 700 1 success";
    assert_eq!(published(behind_a_failure, ""), Ok(false));
    // Run again after it passed: it may be on the site already.
    let failing_now = "71 710 3 failure\n70 700 1 success";
    let attempts = "710/attempts/1 failure\n710/attempts/2 success";
    assert_eq!(published(failing_now, attempts), Ok(false));
    let running_now = "71 710 2 null\n70 700 2 success";
    assert_eq!(published(running_now, "710/attempts/1 success"), Ok(false));
}

/// Scenario: documentation-site: A newer commit did not pass
#[test]
fn a_newer_commit_that_did_not_pass_holds_nothing_back() {
    let failed = "72 720 1 cancelled\n71 710 1 failure\n70 700 1 success\n69 690 1 success";
    assert_eq!(published(failed, ""), Ok(true));
    let running = "71 710 1 null\n70 700 1 success";
    assert_eq!(published(running, ""), Ok(true));
    let failed_twice = "71 710 2 failure\n70 700 1 success";
    assert_eq!(
        published(failed_twice, "710/attempts/1 cancelled"),
        Ok(true)
    );
    // Only newer ones count: this one and those before it have passed too.
    let newest = "70 700 2 success\n69 690 1 success";
    assert_eq!(published(newest, ""), Ok(true));
}

/// Scenario: documentation-site: Newer commits cannot be told
#[test]
fn the_publication_fails_when_the_runs_cannot_be_read() {
    let runs = "70 700 1 success";
    let down = asked(&[("RUNS", runs), ("ATTEMPTS", ""), ("DOWN", "yes")]);
    assert!(down.is_err(), "{down:?}");
    for incomplete in ["", "71 710 1 failure"] {
        let said = published(incomplete, "");
        let named = said.as_ref().is_err_and(|said| said.contains("run 70"));
        assert!(named, "{incomplete:?}: {said:?}");
    }
    // An earlier attempt that cannot be read may have passed.
    let unknown = published("71 710 2 failure\n70 700 1 success", "");
    assert!(unknown.is_err(), "{unknown:?}");
}

/// Scenario: documentation-site: Publications close together
#[test]
fn publications_wait_for_their_turn_and_none_is_cancelled() {
    let jobs = jobs();
    let turn = entries(&jobs["deploy"]["concurrency"]);
    // One group for every run, and a queue: by default a waiting run is
    // cancelled by the next one, also when that one is older.
    let expected = "group: publish-docs\ncancel-in-progress: false\nqueue: max";
    assert_eq!(turn, entries(expected));
    assert_eq!(jobs["build"].get("concurrency"), None);
    assert!(!entries(&read(FILE)).contains_key("concurrency"));
    // The question is asked inside the turn.
    assert_eq!(published("70 700 1 success", ""), Ok(true));
}
