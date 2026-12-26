//! What the workflow that publishes the site has to keep: when it publishes,
//! what may write, and that older content never replaces newer.

mod workflow;

use std::collections::BTreeMap;

use workflow::{FILE, entries, evaluated, holds, jobs, push_to_main, read, run_step, steps};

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

/// Scenario: documentation-site: Rights of the publication
#[test]
fn only_the_job_that_publishes_may_write_and_it_runs_nothing_of_the_repository() {
    let workflow = entries(&read(FILE));
    let rights = entries(&workflow["permissions"]);
    assert_eq!(rights, entries("contents: read"));
    let jobs = jobs();
    assert_eq!(jobs.keys().collect::<Vec<_>>(), ["build", "deploy"]);
    assert_eq!(jobs["build"].get("permissions"), None);
    let rights = entries(&jobs["deploy"]["permissions"]);
    assert_eq!(
        rights,
        entries("actions: read\nid-token: write\npages: write")
    );
    assert_eq!(
        entries(&jobs["deploy"]["environment"]),
        entries("name: github-pages")
    );

    // Without a checkout there is no file of the repository to run, and each
    // action is named with its commit, so that none can be added or moved.
    let actions = |job: &str| -> Vec<String> {
        let used = steps(job).into_iter();
        let used = used.filter_map(|step| step.get("uses").cloned());
        used.map(|used| {
            let (action, commit) = used.split_once('@').expect("a version");
            let hex = commit.bytes().all(|byte| byte.is_ascii_hexdigit());
            assert!(commit.len() == 40 && hex, "{used} is not pinned");
            action.to_owned()
        })
        .collect()
    };
    let build = [
        "actions/checkout",
        "actions/setup-node",
        "actions/upload-pages-artifact",
    ];
    assert_eq!(actions("build"), build);
    assert_eq!(actions("deploy"), ["actions/deploy-pages"]);
    let run: Vec<String> = steps("deploy")
        .iter()
        .filter_map(|step| step.get("id").filter(|_| step.contains_key("run")).cloned())
        .collect();
    assert_eq!(run, ["order"]);

    // No cache and no artifact of another run, and nothing goes on after a
    // failure.
    let node = entries(&steps("build")[2]["with"]);
    assert_eq!(node["package-manager-cache"], "false");
    assert!(!node.contains_key("cache"));
    let checkout = entries(&steps("build")[0]["with"]);
    assert_eq!(checkout["persist-credentials"], "false");
    for part in ["continue-on-error", "always()", "secrets.", "run-id"] {
        assert!(!read(FILE).contains(part), "{FILE} has `{part}`");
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
