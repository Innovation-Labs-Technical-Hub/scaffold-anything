// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** Checks every rule of the contract on a EmailMessage. */
public final class EmailMessageValidator {
    private EmailMessageValidator() {}

    /**
     * Throws when the message breaks a rule.
     *
     * @param message the message to check
     * @throws InvalidMessageException naming the first broken rule
     */
    public static void validate(EmailMessage message) {
        if (!isEmailAddress(message.from())) {
            throw new InvalidMessageException("from", "`from` must be an email address: one `@`, a local part, a dotted domain, no whitespace");
        }
        if (message.to().size() < 1) {
            throw new InvalidMessageException("to", "`to` needs at least 1 item(s)");
        }
        if (!message.to().stream().allMatch(EmailMessageValidator::isEmailAddress)) {
            throw new InvalidMessageException("to", "`to` must be an email address: one `@`, a local part, a dotted domain, no whitespace");
        }
        if (message.subject().length() < 1) {
            throw new InvalidMessageException("subject", "`subject` needs at least 1 character(s)");
        }
        if (message.textBody().isEmpty() && message.htmlBody().isEmpty()) {
            throw new InvalidMessageException("body", "one of text_body, html_body is required");
        }
    }

    private static boolean isEmailAddress(String value) {
        int at = value.indexOf('@');
        String domain = value.substring(at + 1);
        return at > 0
                && at == value.lastIndexOf('@')
                && domain.contains(".")
                && !domain.startsWith(".")
                && !domain.endsWith(".")
                && value.chars().noneMatch(Character::isWhitespace);
    }
}
