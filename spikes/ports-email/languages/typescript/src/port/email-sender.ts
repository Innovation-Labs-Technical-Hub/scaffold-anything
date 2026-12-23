// Generated from schema/email-sender.toml by the port renderer. Do not edit.

/** One message to send. */
export interface EmailMessage {
  /** Sender address. */
  readonly from: string;
  /** Recipient addresses. */
  readonly to: readonly string[];
  /** Subject line. */
  readonly subject: string;
  /** Plain text body. */
  readonly textBody?: string;
  /** HTML body. */
  readonly htmlBody?: string;
  /** Key that makes sending idempotent: a second send with the same key sends nothing and returns the first receipt. */
  readonly idempotencyKey?: string;
}

/** Proof that the provider accepted a message. */
export interface SendReceipt {
  /** Identifier of the accepted message. */
  readonly messageId: string;
}

/** Base class of every error of EmailSender. */
export abstract class EmailSenderError extends Error {
  abstract readonly kind: "InvalidMessage" | "Rejected" | "Unavailable";
  abstract readonly retryable: boolean;
}

/** The message breaks a rule of the contract. `field` names the rule's field. */
export class InvalidMessageError extends EmailSenderError {
  readonly kind = "InvalidMessage" as const;
  readonly retryable = false;
  readonly field: string;

  constructor(field: string, detail: string) {
    super(detail);
    this.name = "InvalidMessageError";
    this.field = field;
  }
}

/** The provider refused the message. */
export class RejectedError extends EmailSenderError {
  readonly kind = "Rejected" as const;
  readonly retryable = false;

  constructor(detail: string) {
    super(detail);
    this.name = "RejectedError";
  }
}

/** The provider cannot be reached now; the same call may succeed later. */
export class UnavailableError extends EmailSenderError {
  readonly kind = "Unavailable" as const;
  readonly retryable = true;

  constructor(detail: string) {
    super(detail);
    this.name = "UnavailableError";
  }
}

/** Sends transactional email through a provider. */
export interface EmailSender {
  /** Sends one message and returns its receipt. */
  send(message: EmailMessage): Promise<SendReceipt>;
}

/** Throws InvalidMessageError when `message` breaks a rule of the contract. */
export function validateEmailMessage(message: EmailMessage): void {
  if (!isEmailAddress(message.from)) {
    throw new InvalidMessageError("from", "`from` must be an email address: one `@`, a local part, a dotted domain, no whitespace");
  }
  if (message.to.length < 1) {
    throw new InvalidMessageError("to", "`to` needs at least 1 item(s)");
  }
  if (!message.to.every(isEmailAddress)) {
    throw new InvalidMessageError("to", "`to` must be an email address: one `@`, a local part, a dotted domain, no whitespace");
  }
  if (message.subject.length < 1) {
    throw new InvalidMessageError("subject", "`subject` needs at least 1 character(s)");
  }
  if (message.textBody === undefined && message.htmlBody === undefined) {
    throw new InvalidMessageError("body", "one of text_body, html_body is required");
  }
}

function isEmailAddress(value: string): boolean {
  const at = value.indexOf("@");
  const domain = value.slice(at + 1);
  return (
    at > 0 &&
    at === value.lastIndexOf("@") &&
    domain.includes(".") &&
    !domain.startsWith(".") &&
    !domain.endsWith(".") &&
    !/\s/.test(value)
  );
}
