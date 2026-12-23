//! Generated from schema/email-sender.toml by the port renderer. Do not edit.
//!
//! Sends transactional email through a provider.

use std::fmt;

/// One message to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailMessage {
    /// Sender address.
    pub from: String,
    /// Recipient addresses.
    pub to: Vec<String>,
    /// Subject line.
    pub subject: String,
    /// Plain text body.
    pub text_body: Option<String>,
    /// HTML body.
    pub html_body: Option<String>,
    /// Key that makes sending idempotent: a second send with the same key sends nothing and returns the first receipt.
    pub idempotency_key: Option<String>,
}

/// Proof that the provider accepted a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendReceipt {
    /// Identifier of the accepted message.
    pub message_id: String,
}

/// Every error of `EmailSender`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailSenderError {
    /// The message breaks a rule of the contract. `field` names the rule's field.
    InvalidMessage {
        /// The field whose rule was broken.
        field: String,
        /// Explains the error to a person.
        detail: String,
    },
    /// The provider refused the message.
    Rejected {
        /// Explains the error to a person.
        detail: String,
    },
    /// The provider cannot be reached now; the same call may succeed later.
    Unavailable {
        /// Explains the error to a person.
        detail: String,
    },
}

impl EmailSenderError {
    /// Whether the same call may succeed later.
    #[must_use]
    pub fn retryable(&self) -> bool {
        matches!(self, Self::Unavailable { .. })
    }
}

impl fmt::Display for EmailSenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMessage { detail, .. } => write!(f, "invalid message: {detail}"),
            Self::Rejected { detail, .. } => write!(f, "rejected: {detail}"),
            Self::Unavailable { detail, .. } => write!(f, "unavailable: {detail}"),
        }
    }
}

impl std::error::Error for EmailSenderError {}

/// Sends transactional email through a provider.
pub trait EmailSender {
    /// Sends one message and returns its receipt.
    ///
    /// # Errors
    ///
    /// Returns a [`EmailSenderError`] when the message is refused or cannot be sent.
    fn send(&self, message: &EmailMessage) -> Result<SendReceipt, EmailSenderError>;
}

/// Checks every rule of the contract on `message`.
///
/// # Errors
///
/// Returns [`EmailSenderError::InvalidMessage`] naming the first broken rule.
pub fn validate_email_message(message: &EmailMessage) -> Result<(), EmailSenderError> {
    if !is_email_address(&message.from) {
        return Err(EmailSenderError::InvalidMessage { field: "from".to_owned(), detail: "`from` must be an email address: one `@`, a local part, a dotted domain, no whitespace".to_owned() });
    }
    if message.to.is_empty() {
        return Err(EmailSenderError::InvalidMessage {
            field: "to".to_owned(),
            detail: "`to` needs at least 1 item(s)".to_owned(),
        });
    }
    if !message.to.iter().all(|a| is_email_address(a)) {
        return Err(EmailSenderError::InvalidMessage { field: "to".to_owned(), detail: "`to` must be an email address: one `@`, a local part, a dotted domain, no whitespace".to_owned() });
    }
    if message.subject.is_empty() {
        return Err(EmailSenderError::InvalidMessage {
            field: "subject".to_owned(),
            detail: "`subject` needs at least 1 character(s)".to_owned(),
        });
    }
    if message.text_body.is_none() && message.html_body.is_none() {
        return Err(EmailSenderError::InvalidMessage {
            field: "body".to_owned(),
            detail: "one of text_body, html_body is required".to_owned(),
        });
    }
    Ok(())
}

fn is_email_address(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !value.chars().any(char::is_whitespace)
}
