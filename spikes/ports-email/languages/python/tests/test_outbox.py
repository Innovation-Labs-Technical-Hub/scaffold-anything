"""The outbox adapter passes the rendered email port contract."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from email_port import EmailSender
from email_port.contract import EmailSenderContract
from outbox import OutboxEmailSender


class OutboxContractTest(EmailSenderContract, unittest.TestCase):
    def make_sender(self) -> EmailSender:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        return OutboxEmailSender(Path(directory.name))


if __name__ == "__main__":
    unittest.main()
