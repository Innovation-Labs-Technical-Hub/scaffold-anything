import { DrizzleQueryError } from 'drizzle-orm';

/**
 * The database refused a statement. The original error holds the statement
 * with its values, which can be personal data, so only names are kept.
 */
export class DatabaseError extends Error {
  override readonly name: string = 'DatabaseError';
  /** The SQLSTATE code of PostgreSQL, or the code of the network error. */
  readonly code: string | undefined;
  readonly table: string | undefined;
  readonly constraint: string | undefined;

  constructor(about: { code?: string; table?: string; constraint?: string }) {
    const names = [about.code, about.table, about.constraint].filter(Boolean).join(', ');
    super(`the database refused a statement (${names || 'no code'})`);
    this.code = about.code;
    this.table = about.table;
    this.constraint = about.constraint;
  }
}

/** Another row already has these values. */
export class UniqueViolation extends DatabaseError {
  override readonly name = 'UniqueViolation';
}

/** Turns an error of the driver into one without values. Others pass through. */
export function withoutValues(error: unknown): unknown {
  if (!(error instanceof DrizzleQueryError)) return error;
  const cause = (error.cause ?? {}) as { code?: string; table?: string; constraint?: string };
  return cause.code === '23505' ? new UniqueViolation(cause) : new DatabaseError(cause);
}
