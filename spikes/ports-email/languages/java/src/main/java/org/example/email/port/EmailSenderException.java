// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** Base of every error of EmailSender. */
public abstract sealed class EmailSenderException extends RuntimeException
        permits InvalidMessageException, RejectedException, UnavailableException {
    private static final long serialVersionUID = 1L;

    /** Creates the error with a detail for a person. */
    protected EmailSenderException(String detail) {
        super(detail);
    }

    /** Whether the same call may succeed later. */
    public abstract boolean retryable();
}
