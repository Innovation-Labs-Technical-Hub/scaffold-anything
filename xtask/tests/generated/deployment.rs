//! What a project notices before it goes into production.

use std::fs;
use std::process::Command;

use crate::broken::{Broken, SERVICE, assert_noticed, assert_noticed_in};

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

/// Scenario: typescript-deployment: Address made up by a client of the Worker
#[test]
#[ignore = "needs an installed project"]
fn a_worker_that_believes_its_clients_about_their_address_would_be_noticed() {
    for combination in ["back-end", "defaults"] {
        assert_noticed_in(
            combination,
            (
                "services/api/src/worker.ts",
                "export default entrance('cf-connecting-ip');",
                "export default entrance('x-client-address');",
            ),
            "src/worker.test.ts",
            "attempts count by the address Cloudflare gives, not by one a client names",
        );
    }
}

/// Scenario: typescript-deployment: Client of the web app on Workers
#[test]
#[ignore = "needs an installed project"]
fn the_web_app_uses_the_entrance_that_believes_it_about_its_clients() {
    const ENTRANCE: &str = "export const fromWebApp = entrance('x-client-address');";
    let binding = Broken::new("defaults")
        .project
        .join("apps/web/wrangler.jsonc");
    let binding = fs::read_to_string(binding).expect("a file of the project");
    assert!(
        binding.contains("\"entrypoint\": \"fromWebApp\""),
        "{binding}"
    );
    assert_noticed(
        "services/api/src/worker.ts",
        ENTRANCE,
        &ENTRANCE.replace("x-client-address", "cf-connecting-ip"),
        "src/worker.test.ts",
        "from the web app, attempts count by the address it gives",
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

/// The header from which the service in the containers takes the address of a
/// client, as Compose puts the files of a combination together.
fn address_header_in_containers(combination: &str) -> Option<String> {
    let output = Command::new("docker")
        .args(["compose", "--profile", "app", "config", "--format", "json"])
        .current_dir(Broken::new(combination).project.as_path())
        .output()
        .expect("Docker with Compose is installed");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
    let config: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let service = &config["services"]["api"];
    assert!(service.is_object(), "no service in {config}");
    let header = service["environment"]["CLIENT_IP_HEADER"].as_str();
    header.map(str::to_owned)
}

/// Scenario: typescript-deployment: Containers with a web app
#[test]
#[ignore = "needs an installed project"]
fn in_containers_the_service_believes_its_web_app_about_addresses() {
    let header = address_header_in_containers("defaults");
    assert_eq!(header.as_deref(), Some("x-client-address"));
}

/// Scenario: typescript-deployment: Containers without a web app
#[test]
#[ignore = "needs an installed project"]
fn in_containers_a_service_without_a_web_app_believes_no_header() {
    assert_eq!(address_header_in_containers("back-end"), None);
}
