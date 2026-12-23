// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** The message breaks a rule of the contract. `field` names the rule's field. */
public final class InvalidMessageException extends EmailSenderException {
    private static final long serialVersionUID = 1L;

    private final String field;

    /** Creates the error for a field and a detail for a person. */
    public InvalidMessageException(String field, String detail) {
        super(detail);
        this.field = field;
    }

    /** The field whose rule was broken. */
    public String field() {
        return field;
    }

    @Override
    public boolean retryable() {
        return false;
    }
}
