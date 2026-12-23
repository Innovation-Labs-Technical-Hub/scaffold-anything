// Generated from schema/email-sender.toml by the port renderer. Do not edit.

package org.example.email.port;

/** The provider cannot be reached now; the same call may succeed later. */
public final class UnavailableException extends EmailSenderException {
    private static final long serialVersionUID = 1L;

    /** Creates the error with a detail for a person. */
    public UnavailableException(String detail) {
        super(detail);
    }

    @Override
    public boolean retryable() {
        return true;
    }
}
