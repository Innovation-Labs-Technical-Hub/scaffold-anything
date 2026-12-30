//! Where the web app listens when a workflow runs the flow on an emulator. The
//! emulator reaches the computer on 127.0.0.1, and nothing else. The web app of
//! a project listens on whatever Node takes `localhost` for.

mod workflow;

use std::process::Command;

use workflow::{WORKFLOWS, parts, read, step};

/// What a server of Node listens on for `localhost`, with the settings of the
/// step that starts it.
const LISTEN: &str = "const server = require('node:net').createServer(); \
    server.listen(0, 'localhost', () => { console.log(server.address().address); server.close(); });";

/// Scenario: typescript-mobile: Web app the emulator reaches
#[test]
fn the_web_app_listens_where_the_emulator_arrives() {
    for workflow in WORKFLOWS {
        let lines = step(&read(workflow), "Start the service and the web app");
        let (settings, script) = parts(&lines);
        assert!(script.contains("mise run dev"), "{workflow}: {script}");
        let node = Command::new("node")
            .args(["-e", LISTEN])
            .env_remove("NODE_OPTIONS")
            .envs(settings)
            .output()
            .expect("node");
        let address = String::from_utf8_lossy(&node.stdout);
        assert_eq!(address.trim(), "127.0.0.1", "{workflow}");
    }
}

/// Scenario: typescript-mobile: Web app the emulator reaches
#[test]
fn no_other_step_orders_the_addresses_otherwise() {
    for workflow in WORKFLOWS {
        let text = read(workflow);
        let step = step(&text, "Start the service and the web app").join("\n");
        assert_eq!(step.matches("NODE_OPTIONS").count(), 1, "{workflow}");
        assert_eq!(text.matches("NODE_OPTIONS").count(), 1, "{workflow}");
    }
}
