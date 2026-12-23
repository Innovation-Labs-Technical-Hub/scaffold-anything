import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { emailSenderContract } from "../port/email-sender-contract.ts";
import { OutboxEmailSender } from "./outbox-email-sender.ts";

emailSenderContract(() => new OutboxEmailSender(mkdtempSync(join(tmpdir(), "outbox-"))));
