package org.example.email.outbox;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.util.List;
import org.example.email.port.EmailSenderContract;

/** Runs the rendered contract against the outbox; exits non-zero on any failure. */
public final class OutboxEmailSenderContractTest {
    private OutboxEmailSenderContractTest() {}

    public static void main(String[] args) {
        List<String> failures = EmailSenderContract.run(() -> {
            try {
                return new OutboxEmailSender(Files.createTempDirectory("outbox-"));
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        });
        failures.forEach(System.err::println);
        if (!failures.isEmpty()) {
            System.exit(1);
        }
        System.out.println("OutboxEmailSender passes the EmailSender contract");
    }
}
