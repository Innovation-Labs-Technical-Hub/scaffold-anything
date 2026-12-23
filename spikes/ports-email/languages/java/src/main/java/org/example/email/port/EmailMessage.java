// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

import java.util.List;
import java.util.Objects;
import java.util.Optional;

/**
 * One message to send.
 *
 * @param from Sender address.
 * @param to Recipient addresses.
 * @param subject Subject line.
 * @param textBody Plain text body.
 * @param htmlBody HTML body.
 * @param idempotencyKey Key that makes sending idempotent: a second send with the same key sends nothing and returns the first receipt.
 */
public record EmailMessage(String from, List<String> to, String subject, Optional<String> textBody, Optional<String> htmlBody, Optional<String> idempotencyKey) {
    /** Rejects null components and copies lists. */
    public EmailMessage {
        Objects.requireNonNull(from, "from");
        to = List.copyOf(to);
        Objects.requireNonNull(subject, "subject");
        Objects.requireNonNull(textBody, "textBody");
        Objects.requireNonNull(htmlBody, "htmlBody");
        Objects.requireNonNull(idempotencyKey, "idempotencyKey");
    }
}
