//! Generated from schema/email-sender.toml by the port renderer. Do not edit.
//!
//! The contract every `EmailSender` adapter passes.

use crate::port::EmailMessage;

/// Contract fixture `valid`.
#[must_use]
pub fn valid() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec!["ada@example.com".to_owned()],
        subject: "Welcome".to_owned(),
        text_body: Some("Hello Ada".to_owned()),
        html_body: None,
        idempotency_key: None,
    }
}

/// Contract fixture `other`.
#[must_use]
pub fn other() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec![
            "grace@example.com".to_owned(),
            "alan@example.com".to_owned(),
        ],
        subject: "Report".to_owned(),
        text_body: None,
        html_body: Some("<p>Ready</p>".to_owned()),
        idempotency_key: None,
    }
}

/// Contract fixture `keyed`.
#[must_use]
pub fn keyed() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec!["ada@example.com".to_owned()],
        subject: "Receipt".to_owned(),
        text_body: Some("Paid".to_owned()),
        html_body: None,
        idempotency_key: Some("order-42-paid".to_owned()),
    }
}

/// Contract fixture `no_recipients`.
#[must_use]
pub fn no_recipients() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec![],
        subject: "Nobody".to_owned(),
        text_body: Some("x".to_owned()),
        html_body: None,
        idempotency_key: None,
    }
}

/// Contract fixture `bad_recipient`.
#[must_use]
pub fn bad_recipient() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec!["not-an-address".to_owned()],
        subject: "Bad".to_owned(),
        text_body: Some("x".to_owned()),
        html_body: None,
        idempotency_key: None,
    }
}

/// Contract fixture `bad_sender`.
#[must_use]
pub fn bad_sender() -> EmailMessage {
    EmailMessage {
        from: "sender at example.com".to_owned(),
        to: vec!["ada@example.com".to_owned()],
        subject: "Bad".to_owned(),
        text_body: Some("x".to_owned()),
        html_body: None,
        idempotency_key: None,
    }
}

/// Contract fixture `empty_subject`.
#[must_use]
pub fn empty_subject() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec!["ada@example.com".to_owned()],
        subject: String::new(),
        text_body: Some("x".to_owned()),
        html_body: None,
        idempotency_key: None,
    }
}

/// Contract fixture `no_body`.
#[must_use]
pub fn no_body() -> EmailMessage {
    EmailMessage {
        from: "sender@example.com".to_owned(),
        to: vec!["ada@example.com".to_owned()],
        subject: "Empty".to_owned(),
        text_body: None,
        html_body: None,
        idempotency_key: None,
    }
}

/// Expands to one test per contract case. `$new_sender` is evaluated anew in each test.
#[macro_export]
macro_rules! email_sender_contract {
    ($new_sender:expr) => {
        #[test]
        fn accepts_a_valid_message() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let receipt = sender.send(&$crate::contract::valid()).expect("send succeeds");
            assert!(!receipt.message_id.is_empty());
        }
        #[test]
        fn the_same_idempotency_key_returns_the_same_receipt() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let first = sender.send(&$crate::contract::keyed()).expect("first send succeeds");
            let second = sender.send(&$crate::contract::keyed()).expect("second send succeeds");
            assert_eq!(first.message_id, second.message_id);
        }
        #[test]
        fn different_messages_get_different_receipts() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let first = sender.send(&$crate::contract::valid()).expect("first send succeeds");
            let second = sender.send(&$crate::contract::other()).expect("second send succeeds");
            assert_ne!(first.message_id, second.message_id);
        }
        #[test]
        fn refuses_a_message_without_recipients() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let result = sender.send(&$crate::contract::no_recipients());
            assert!(
                matches!(&result, Err($crate::port::EmailSenderError::InvalidMessage { field, .. }) if field == "to"),
                "want InvalidMessage on to, got {result:?}"
            );
        }
        #[test]
        fn refuses_a_malformed_recipient() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let result = sender.send(&$crate::contract::bad_recipient());
            assert!(
                matches!(&result, Err($crate::port::EmailSenderError::InvalidMessage { field, .. }) if field == "to"),
                "want InvalidMessage on to, got {result:?}"
            );
        }
        #[test]
        fn refuses_a_malformed_sender() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let result = sender.send(&$crate::contract::bad_sender());
            assert!(
                matches!(&result, Err($crate::port::EmailSenderError::InvalidMessage { field, .. }) if field == "from"),
                "want InvalidMessage on from, got {result:?}"
            );
        }
        #[test]
        fn refuses_an_empty_subject() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let result = sender.send(&$crate::contract::empty_subject());
            assert!(
                matches!(&result, Err($crate::port::EmailSenderError::InvalidMessage { field, .. }) if field == "subject"),
                "want InvalidMessage on subject, got {result:?}"
            );
        }
        #[test]
        fn refuses_a_message_without_body() {
            use $crate::port::EmailSender as _;
            let sender = $new_sender;
            let result = sender.send(&$crate::contract::no_body());
            assert!(
                matches!(&result, Err($crate::port::EmailSenderError::InvalidMessage { field, .. }) if field == "body"),
                "want InvalidMessage on body, got {result:?}"
            );
        }
    };
}
