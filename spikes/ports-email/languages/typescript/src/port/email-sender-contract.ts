// Generated from schema/email-sender.toml by the port renderer. Do not edit.

import assert from "node:assert/strict";
import { test } from "node:test";

import { type EmailMessage, type EmailSender, InvalidMessageError } from "./email-sender.ts";

const fixtures = {
  valid: { from: "sender@example.com", to: ["ada@example.com"], subject: "Welcome", textBody: "Hello Ada" },
  other: { from: "sender@example.com", to: ["grace@example.com", "alan@example.com"], subject: "Report", htmlBody: "<p>Ready</p>" },
  keyed: { from: "sender@example.com", to: ["ada@example.com"], subject: "Receipt", textBody: "Paid", idempotencyKey: "order-42-paid" },
  noRecipients: { from: "sender@example.com", to: [], subject: "Nobody", textBody: "x" },
  badRecipient: { from: "sender@example.com", to: ["not-an-address"], subject: "Bad", textBody: "x" },
  badSender: { from: "sender at example.com", to: ["ada@example.com"], subject: "Bad", textBody: "x" },
  emptySubject: { from: "sender@example.com", to: ["ada@example.com"], subject: "", textBody: "x" },
  noBody: { from: "sender@example.com", to: ["ada@example.com"], subject: "Empty" },
} satisfies Record<string, EmailMessage>;

/** Registers every contract case for an adapter; each case gets a new sender. */
export function emailSenderContract(newSender: () => EmailSender | Promise<EmailSender>): void {
  test("accepts_a_valid_message", async () => {
    const sender = await newSender();
    const receipt = await sender.send(fixtures.valid);
    assert.ok(receipt.messageId.length > 0);
  });
  test("the_same_idempotency_key_returns_the_same_receipt", async () => {
    const sender = await newSender();
    const first = await sender.send(fixtures.keyed);
    const second = await sender.send(fixtures.keyed);
    assert.equal(second.messageId, first.messageId);
  });
  test("different_messages_get_different_receipts", async () => {
    const sender = await newSender();
    const first = await sender.send(fixtures.valid);
    const second = await sender.send(fixtures.other);
    assert.notEqual(second.messageId, first.messageId);
  });
  test("refuses_a_message_without_recipients", async () => {
    const sender = await newSender();
    await assert.rejects(sender.send(fixtures.noRecipients), (error: unknown) => error instanceof InvalidMessageError && error.field === "to");
  });
  test("refuses_a_malformed_recipient", async () => {
    const sender = await newSender();
    await assert.rejects(sender.send(fixtures.badRecipient), (error: unknown) => error instanceof InvalidMessageError && error.field === "to");
  });
  test("refuses_a_malformed_sender", async () => {
    const sender = await newSender();
    await assert.rejects(sender.send(fixtures.badSender), (error: unknown) => error instanceof InvalidMessageError && error.field === "from");
  });
  test("refuses_an_empty_subject", async () => {
    const sender = await newSender();
    await assert.rejects(sender.send(fixtures.emptySubject), (error: unknown) => error instanceof InvalidMessageError && error.field === "subject");
  });
  test("refuses_a_message_without_body", async () => {
    const sender = await newSender();
    await assert.rejects(sender.send(fixtures.noBody), (error: unknown) => error instanceof InvalidMessageError && error.field === "body");
  });
}
