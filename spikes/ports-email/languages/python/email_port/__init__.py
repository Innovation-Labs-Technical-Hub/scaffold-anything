# Generated from schema/email-sender.toml by the port renderer. Do not edit.
"""Sends transactional email through a provider."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True, kw_only=True)
class EmailMessage:
    """One message to send."""

    from_: str
    """Sender address."""
    to: tuple[str, ...]
    """Recipient addresses."""
    subject: str
    """Subject line."""
    text_body: str | None = None
    """Plain text body."""
    html_body: str | None = None
    """HTML body."""
    idempotency_key: str | None = None
    """Key that makes sending idempotent: a second send with the same key sends nothing and returns the first receipt."""


@dataclass(frozen=True, kw_only=True)
class SendReceipt:
    """Proof that the provider accepted a message."""

    message_id: str
    """Identifier of the accepted message."""


class EmailSenderError(Exception):
    """Base of every error of EmailSender."""

    retryable: bool = False

    def __init__(self, detail: str) -> None:
        super().__init__(detail)
        self.detail = detail


class InvalidMessageError(EmailSenderError):
    """The message breaks a rule of the contract. `field` names the rule's field."""

    retryable = False

    def __init__(self, field: str, detail: str) -> None:
        super().__init__(detail)
        self.field = field


class RejectedError(EmailSenderError):
    """The provider refused the message."""

    retryable = False


class UnavailableError(EmailSenderError):
    """The provider cannot be reached now; the same call may succeed later."""

    retryable = True


class EmailSender(Protocol):
    """Sends transactional email through a provider."""

    def send(self, message: EmailMessage) -> SendReceipt:
        """Sends one message and returns its receipt."""
        ...


def validate_email_message(message: EmailMessage) -> None:
    """Raise InvalidMessageError naming the first rule the message breaks."""
    if not _is_email_address(message.from_):
        raise InvalidMessageError("from", "`from` must be an email address: one `@`, a local part, a dotted domain, no whitespace")
    if len(message.to) < 1:
        raise InvalidMessageError("to", "`to` needs at least 1 item(s)")
    if not all(_is_email_address(a) for a in message.to):
        raise InvalidMessageError("to", "`to` must be an email address: one `@`, a local part, a dotted domain, no whitespace")
    if len(message.subject) < 1:
        raise InvalidMessageError("subject", "`subject` needs at least 1 character(s)")
    if message.text_body is None and message.html_body is None:
        raise InvalidMessageError("body", "one of text_body, html_body is required")


def _is_email_address(value: str) -> bool:
    local, at, domain = value.partition("@")
    return (
        bool(at)
        and bool(local)
        and "@" not in domain
        and "." in domain
        and not domain.startswith(".")
        and not domain.endswith(".")
        and not any(c.isspace() for c in value)
    )
