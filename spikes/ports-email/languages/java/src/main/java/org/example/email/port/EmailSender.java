// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** Sends transactional email through a provider. */
public interface EmailSender {
    /**
     * Sends one message and returns its receipt.
     *
     * @param message the message
     * @return the receipt
     * @throws EmailSenderException when the message is refused or cannot be sent
     */
    SendReceipt send(EmailMessage message);
}
