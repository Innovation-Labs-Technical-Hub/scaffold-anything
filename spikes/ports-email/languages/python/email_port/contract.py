# Generated from schema/email-sender.toml by the port renderer. Do not edit.
"""The contract every EmailSender adapter passes."""

from __future__ import annotations

from email_port import EmailMessage, EmailSender, InvalidMessageError

FIXTURES = {
    "valid": EmailMessage(from_="sender@example.com", to=("ada@example.com",), subject="Welcome", text_body="Hello Ada"),
    "other": EmailMessage(from_="sender@example.com", to=("grace@example.com", "alan@example.com",), subject="Report", html_body="<p>Ready</p>"),
    "keyed": EmailMessage(from_="sender@example.com", to=("ada@example.com",), subject="Receipt", text_body="Paid", idempotency_key="order-42-paid"),
    "no_recipients": EmailMessage(from_="sender@example.com", to=(), subject="Nobody", text_body="x"),
    "bad_recipient": EmailMessage(from_="sender@example.com", to=("not-an-address",), subject="Bad", text_body="x"),
    "bad_sender": EmailMessage(from_="sender at example.com", to=("ada@example.com",), subject="Bad", text_body="x"),
    "empty_subject": EmailMessage(from_="sender@example.com", to=("ada@example.com",), subject="", text_body="x"),
    "no_body": EmailMessage(from_="sender@example.com", to=("ada@example.com",), subject="Empty"),
}


class EmailSenderContract:
    """Mix into a unittest.TestCase and implement make_sender; each case gets a new sender."""

    def make_sender(self) -> EmailSender:
        raise NotImplementedError

    def test_accepts_a_valid_message(self) -> None:
        sender = self.make_sender()
        receipt = sender.send(FIXTURES["valid"])
        assert receipt.message_id

    def test_the_same_idempotency_key_returns_the_same_receipt(self) -> None:
        sender = self.make_sender()
        first = sender.send(FIXTURES["keyed"])
        second = sender.send(FIXTURES["keyed"])
        assert first.message_id == second.message_id

    def test_different_messages_get_different_receipts(self) -> None:
        sender = self.make_sender()
        first = sender.send(FIXTURES["valid"])
        second = sender.send(FIXTURES["other"])
        assert first.message_id != second.message_id

    def test_refuses_a_message_without_recipients(self) -> None:
        sender = self.make_sender()
        try:
            sender.send(FIXTURES["no_recipients"])
        except InvalidMessageError as error:
            assert error.field == "to"
        else:
            raise AssertionError("want InvalidMessage on to")

    def test_refuses_a_malformed_recipient(self) -> None:
        sender = self.make_sender()
        try:
            sender.send(FIXTURES["bad_recipient"])
        except InvalidMessageError as error:
            assert error.field == "to"
        else:
            raise AssertionError("want InvalidMessage on to")

    def test_refuses_a_malformed_sender(self) -> None:
        sender = self.make_sender()
        try:
            sender.send(FIXTURES["bad_sender"])
        except InvalidMessageError as error:
            assert error.field == "from"
        else:
            raise AssertionError("want InvalidMessage on from")

    def test_refuses_an_empty_subject(self) -> None:
        sender = self.make_sender()
        try:
            sender.send(FIXTURES["empty_subject"])
        except InvalidMessageError as error:
            assert error.field == "subject"
        else:
            raise AssertionError("want InvalidMessage on subject")

    def test_refuses_a_message_without_body(self) -> None:
        sender = self.make_sender()
        try:
            sender.send(FIXTURES["no_body"])
        except InvalidMessageError as error:
            assert error.field == "body"
        else:
            raise AssertionError("want InvalidMessage on body")
