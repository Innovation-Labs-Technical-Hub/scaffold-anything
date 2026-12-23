//! Hand-written adapter: writes each message as an .eml file into a
//! directory, the way a development outbox does. Idempotent per key.

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::port::{
    EmailMessage, EmailSender, EmailSenderError, SendReceipt, validate_email_message,
};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Writes messages into a directory.
#[derive(Debug)]
pub struct OutboxEmailSender {
    directory: PathBuf,
}

impl OutboxEmailSender {
    /// An outbox in `directory`, created on first send.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

impl EmailSender for OutboxEmailSender {
    fn send(&self, message: &EmailMessage) -> Result<SendReceipt, EmailSenderError> {
        validate_email_message(message)?;
        let message_id = match &message.idempotency_key {
            Some(key) => format!("key-{}", hex(key.as_bytes())),
            None => unique_id(),
        };
        let path = self.directory.join(format!("{message_id}.eml"));
        if path.exists() {
            return Ok(SendReceipt { message_id });
        }
        let unavailable = |e: std::io::Error| EmailSenderError::Unavailable {
            detail: format!("cannot write to the outbox: {e}"),
        };
        fs::create_dir_all(&self.directory).map_err(unavailable)?;
        fs::write(&path, eml(&message_id, message)).map_err(unavailable)?;
        Ok(SendReceipt { message_id })
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn unique_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{:x}-{sequence:x}", std::process::id())
}

fn eml(message_id: &str, m: &EmailMessage) -> String {
    let (kind, body) = match (&m.text_body, &m.html_body) {
        (Some(text), _) => ("text/plain", text.as_str()),
        (None, Some(html)) => ("text/html", html.as_str()),
        (None, None) => ("text/plain", ""),
    };
    format!(
        "Message-ID: <{message_id}@outbox>\r\nFrom: {}\r\nTo: {}\r\nSubject: {}\r\nContent-Type: {kind}; charset=utf-8\r\n\r\n{body}\r\n",
        m.from,
        m.to.join(", "),
        m.subject
    )
}
