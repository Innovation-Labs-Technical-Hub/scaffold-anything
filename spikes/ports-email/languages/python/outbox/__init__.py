"""Hand-written adapter: writes each message as an .eml file into a directory,
the way a development outbox does. Idempotent per key."""

from __future__ import annotations

import uuid
from pathlib import Path

from email_port import EmailMessage, SendReceipt, UnavailableError, validate_email_message


class OutboxEmailSender:
    """Writes messages into a directory, created on first send."""

    def __init__(self, directory: Path) -> None:
        self._directory = directory

    def send(self, message: EmailMessage) -> SendReceipt:
        validate_email_message(message)
        if message.idempotency_key is None:
            message_id = uuid.uuid4().hex
        else:
            message_id = "key-" + message.idempotency_key.encode().hex()
        path = self._directory / f"{message_id}.eml"
        if path.exists():
            return SendReceipt(message_id=message_id)
        try:
            self._directory.mkdir(parents=True, exist_ok=True)
            path.write_text(_eml(message_id, message), encoding="utf-8")
        except OSError as error:
            raise UnavailableError(f"cannot write to the outbox: {error}") from error
        return SendReceipt(message_id=message_id)


def _eml(message_id: str, m: EmailMessage) -> str:
    kind = "text/plain" if m.text_body is not None else "text/html"
    body = m.text_body if m.text_body is not None else (m.html_body or "")
    headers = [
        f"Message-ID: <{message_id}@outbox>",
        f"From: {m.from_}",
        f"To: {', '.join(m.to)}",
        f"Subject: {m.subject}",
        f"Content-Type: {kind}; charset=utf-8",
    ]
    return "\r\n".join(headers) + "\r\n\r\n" + body + "\r\n"
