// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.function.Supplier;

/** The contract every EmailSender adapter passes. Each case gets a new sender. */
public final class EmailSenderContract {
    private EmailSenderContract() {}

    /**
     * Runs every case.
     *
     * @param newSender makes a new sender for each case
     * @return the failures, empty when the adapter passes
     */
    public static List<String> run(Supplier<EmailSender> newSender) {
        List<String> failures = new ArrayList<>();
        try {
            EmailSender sender = newSender.get();
            if (sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "Welcome", Optional.of("Hello Ada"), Optional.empty(), Optional.empty())).messageId().isEmpty()) {
                failures.add("accepts_a_valid_message: the receipt has no id");
            }
        } catch (RuntimeException e) {
            failures.add("accepts_a_valid_message: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            String first = sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "Receipt", Optional.of("Paid"), Optional.empty(), Optional.of("order-42-paid"))).messageId();
            String second = sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "Receipt", Optional.of("Paid"), Optional.empty(), Optional.of("order-42-paid"))).messageId();
            if (!first.equals(second)) {
                failures.add("the_same_idempotency_key_returns_the_same_receipt: " + first + " / " + second);
            }
        } catch (RuntimeException e) {
            failures.add("the_same_idempotency_key_returns_the_same_receipt: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            String first = sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "Welcome", Optional.of("Hello Ada"), Optional.empty(), Optional.empty())).messageId();
            String second = sender.send(new EmailMessage("sender@example.com", List.of("grace@example.com", "alan@example.com"), "Report", Optional.empty(), Optional.of("<p>Ready</p>"), Optional.empty())).messageId();
            if (first.equals(second)) {
                failures.add("different_messages_get_different_receipts: " + first + " / " + second);
            }
        } catch (RuntimeException e) {
            failures.add("different_messages_get_different_receipts: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            try {
                sender.send(new EmailMessage("sender@example.com", List.of(), "Nobody", Optional.of("x"), Optional.empty(), Optional.empty()));
                failures.add("refuses_a_message_without_recipients: no error");
            } catch (InvalidMessageException e) {
                if (!e.field().equals("to")) {
                    failures.add("refuses_a_message_without_recipients: wrong field " + e.field());
                }
            }
        } catch (RuntimeException e) {
            failures.add("refuses_a_message_without_recipients: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            try {
                sender.send(new EmailMessage("sender@example.com", List.of("not-an-address"), "Bad", Optional.of("x"), Optional.empty(), Optional.empty()));
                failures.add("refuses_a_malformed_recipient: no error");
            } catch (InvalidMessageException e) {
                if (!e.field().equals("to")) {
                    failures.add("refuses_a_malformed_recipient: wrong field " + e.field());
                }
            }
        } catch (RuntimeException e) {
            failures.add("refuses_a_malformed_recipient: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            try {
                sender.send(new EmailMessage("sender at example.com", List.of("ada@example.com"), "Bad", Optional.of("x"), Optional.empty(), Optional.empty()));
                failures.add("refuses_a_malformed_sender: no error");
            } catch (InvalidMessageException e) {
                if (!e.field().equals("from")) {
                    failures.add("refuses_a_malformed_sender: wrong field " + e.field());
                }
            }
        } catch (RuntimeException e) {
            failures.add("refuses_a_malformed_sender: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            try {
                sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "", Optional.of("x"), Optional.empty(), Optional.empty()));
                failures.add("refuses_an_empty_subject: no error");
            } catch (InvalidMessageException e) {
                if (!e.field().equals("subject")) {
                    failures.add("refuses_an_empty_subject: wrong field " + e.field());
                }
            }
        } catch (RuntimeException e) {
            failures.add("refuses_an_empty_subject: " + e);
        }
        try {
            EmailSender sender = newSender.get();
            try {
                sender.send(new EmailMessage("sender@example.com", List.of("ada@example.com"), "Empty", Optional.empty(), Optional.empty(), Optional.empty()));
                failures.add("refuses_a_message_without_body: no error");
            } catch (InvalidMessageException e) {
                if (!e.field().equals("body")) {
                    failures.add("refuses_a_message_without_body: wrong field " + e.field());
                }
            }
        } catch (RuntimeException e) {
            failures.add("refuses_a_message_without_body: " + e);
        }
        return failures;
    }
}
