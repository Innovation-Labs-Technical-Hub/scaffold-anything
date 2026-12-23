// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

import java.util.Objects;

/**
 * Proof that the provider accepted a message.
 *
 * @param messageId Identifier of the accepted message.
 */
public record SendReceipt(String messageId) {
    /** Rejects null components and copies lists. */
    public SendReceipt {
        Objects.requireNonNull(messageId, "messageId");
    }
}
