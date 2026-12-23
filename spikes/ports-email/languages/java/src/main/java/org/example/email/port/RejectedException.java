// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** The provider refused the message. */
public final class RejectedException extends EmailSenderException {
    private static final long serialVersionUID = 1L;

    /** Creates the error with a detail for a person. */
    public RejectedException(String detail) {
        super(detail);
    }

    @Override
    public boolean retryable() {
        return false;
    }
}
