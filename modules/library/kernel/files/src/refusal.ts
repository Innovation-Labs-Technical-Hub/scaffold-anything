/** What kind of no it is. An adapter turns it into its own language, such as an HTTP status. */
export type RefusalKind = 'invalid' | 'not-found' | 'conflict';

/**
 * A rule said no. The code is part of the contract with callers, who can act
 * on it or translate it. Any other error is a defect and tells callers nothing.
 */
export class Refusal extends Error {
  override readonly name = 'Refusal';
  readonly kind: RefusalKind;
  readonly code: string;

  constructor(kind: RefusalKind, code: string) {
    super(`${kind}: ${code}`);
    this.kind = kind;
    this.code = code;
  }
}
