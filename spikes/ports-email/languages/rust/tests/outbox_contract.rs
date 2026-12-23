//! The outbox adapter passes the rendered email port contract.

use email_port_spike::email_sender_contract;
use email_port_spike::outbox::OutboxEmailSender;

fn new_outbox() -> OutboxEmailSender {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "outbox-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    OutboxEmailSender::new(dir)
}

email_sender_contract!(new_outbox());
