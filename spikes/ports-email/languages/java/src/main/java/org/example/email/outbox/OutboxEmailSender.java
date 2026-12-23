package org.example.email.outbox;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HexFormat;
import java.util.UUID;
import org.example.email.port.EmailMessage;
import org.example.email.port.EmailMessageValidator;
import org.example.email.port.EmailSender;
import org.example.email.port.SendReceipt;
import org.example.email.port.UnavailableException;

/**
 * Hand-written adapter: writes each message as an .eml file into a directory, the way a
 * development outbox does. Idempotent per key.
 */
public final class OutboxEmailSender implements EmailSender {
    private final Path directory;

    /** An outbox in {@code directory}, created on first send. */
    public OutboxEmailSender(Path directory) {
        this.directory = directory;
    }

    @Override
    public SendReceipt send(EmailMessage message) {
        EmailMessageValidator.validate(message);
        String messageId = message.idempotencyKey()
                .map(key -> "key-" + HexFormat.of().formatHex(key.getBytes(StandardCharsets.UTF_8)))
                .orElseGet(() -> UUID.randomUUID().toString());
        Path path = directory.resolve(messageId + ".eml");
        if (Files.exists(path)) {
            return new SendReceipt(messageId);
        }
        try {
            Files.createDirectories(directory);
            Files.writeString(path, eml(messageId, message));
        } catch (IOException e) {
            throw new UnavailableException("cannot write to the outbox: " + e.getMessage());
        }
        return new SendReceipt(messageId);
    }

    private static String eml(String messageId, EmailMessage m) {
        boolean text = m.textBody().isPresent();
        String body = m.textBody().or(m::htmlBody).orElse("");
        return String.join("\r\n",
                "Message-ID: <" + messageId + "@outbox>",
                "From: " + m.from(),
                "To: " + String.join(", ", m.to()),
                "Subject: " + m.subject(),
                "Content-Type: " + (text ? "text/plain" : "text/html") + "; charset=utf-8",
                "",
                body,
                "");
    }
}
