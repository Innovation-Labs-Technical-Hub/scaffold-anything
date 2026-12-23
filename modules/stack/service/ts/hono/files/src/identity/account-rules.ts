// What Better Auth leaves open: the name of an account, and what a new
// password ends.

import type { Connection } from '@repo/database/service';
import { NewAccount } from '@repo/sample-service-contract';
import { APIError, createAuthMiddleware } from 'better-auth/api';
import { and, eq, like } from 'drizzle-orm';
import { verification } from './tables.ts';

/** Every link for choosing a password that this user was sent stops working. */
export async function forgetResetLinks(connection: Connection, userId: string) {
  // This is how Better Auth stores them.
  const links = and(eq(verification.value, userId), like(verification.identifier, 'reset-password:%'));
  await connection.delete(verification).where(links);
}

/** PostgreSQL cannot hold one in a text. */
function hasZeroByte(body: unknown): boolean {
  let isFound = false;
  JSON.stringify(body, (key, value) => {
    isFound ||= key.includes('\0') || (typeof value === 'string' && value.includes('\0'));
    return value;
  });
  return isFound;
}

export const accountHooks = (connection: Connection) => ({
  before: createAuthMiddleware(async (ctx) => {
    // Both are checked before it is known whether the address has an account,
    // so that the answer does not tell.
    if (hasZeroByte(ctx.body))
      throw new APIError('BAD_REQUEST', { code: 'NOT_VALID', message: 'Not a text' });
    const isNewName = ctx.path === '/update-user' && ctx.body?.name !== undefined;
    if (ctx.path === '/sign-up/email' || isNewName) {
      const { success, data: name } = NewAccount.shape.name.safeParse(ctx.body?.name);
      if (!success) throw new APIError('BAD_REQUEST', { code: 'NAME_NOT_VALID', message: 'Not a name' });
      return { context: { ...ctx, body: { ...ctx.body, name } } };
    }
    if (ctx.path === '/change-password') {
      return { context: { ...ctx, body: { ...ctx.body, revokeOtherSessions: true } } };
    }
    return undefined;
  }),
  after: createAuthMiddleware(async (ctx) => {
    const { newSession } = ctx.context;
    if (ctx.path === '/change-password' && newSession) await forgetResetLinks(connection, newSession.user.id);
  }),
});
