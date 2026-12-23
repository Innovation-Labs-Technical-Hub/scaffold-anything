// Hand-written adapter: writes each message as an .eml file into a directory,
// the way a development outbox does. Idempotent per key.
import { randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import {
  type EmailMessage,
  type EmailSender,
  type SendReceipt,
  UnavailableError,
  validateEmailMessage,
} from "../port/email-sender.ts";

export class OutboxEmailSender implements EmailSender {
  readonly #directory: string;

  constructor(directory: string) {
    this.#directory = directory;
  }

  async send(message: EmailMessage): Promise<SendReceipt> {
    validateEmailMessage(message);
    const messageId =
      message.idempotencyKey === undefined
        ? randomUUID()
        : `key-${Buffer.from(message.idempotencyKey).toString("hex")}`;
    const path = join(this.#directory, `${messageId}.eml`);
    if (existsSync(path)) {
      return { messageId };
    }
    try {
      await mkdir(this.#directory, { recursive: true });
      await writeFile(path, toEml(messageId, message), { flag: "wx" });
    } catch (error) {
      throw new UnavailableError(`cannot write to the outbox: ${String(error)}`);
    }
    return { messageId };
  }
}

function toEml(messageId: string, message: EmailMessage): string {
  const headers = [
    `Message-ID: <${messageId}@outbox>`,
    `From: ${message.from}`,
    `To: ${message.to.join(", ")}`,
    `Subject: ${message.subject}`,
    `Content-Type: ${message.textBody === undefined ? "text/html" : "text/plain"}; charset=utf-8`,
  ];
  return `${headers.join("\r\n")}\r\n\r\n${message.textBody ?? message.htmlBody ?? ""}\r\n`;
}
