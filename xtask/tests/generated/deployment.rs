//! What a project notices before it goes into production.

use crate::broken::{Broken, SERVICE, assert_noticed};

/// Scenario: typescript-deployment: Code that Workers cannot run
#[test]
#[ignore = "needs an installed project"]
fn code_that_only_bun_can_run_is_refused_for_workers() {
    let broken = Broken::new("defaults").edit(
        "services/api/src/worker.ts",
        "import { readConfig } from './config.ts';",
        "import 'bun:sqlite';\nimport { readConfig } from './config.ts';",
    );
    let output = broken.refused(SERVICE, &["run", "workers"]);
    assert!(output.contains("bun:sqlite"), "{output}");
}

/// Scenario: typescript-deployment: Mail after the answer
#[test]
#[ignore = "needs an installed project"]
fn a_mail_that_ends_with_the_request_would_be_noticed() {
    assert_noticed(
        "services/api/src/worker.ts",
        "later: (task) => running.push(task),",
        "",
        "src/worker.test.ts",
        "a mail is sent although the request has ended",
    );
}

/// Scenario: typescript-deployment: Lock file not committed
#[test]
#[ignore = "needs an installed project"]
fn a_missing_lock_file_stops_with_instructions() {
    let broken = Broken::new("defaults").without("bun.lock");
    let output = broken.refused(".", &["tools/lock-file.mjs"]);
    assert!(output.contains("commit the file it writes"), "{output}");
}
