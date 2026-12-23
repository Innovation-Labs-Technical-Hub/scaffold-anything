import type { Connection, Scope } from '@repo/database/service';
import { organization as organizations } from 'better-auth/plugins';
import { and, asc, eq } from 'drizzle-orm';
import { member, organization, user } from './tables.ts';

/**
 * What sign-in needs besides users: workspaces. A workspace is an
 * organization of Better Auth and the tenant of the data. Everybody starts
 * with one of their own.
 */
export const scoped = (connection: Connection) => ({
  plugins: [
    organizations({
      // The rows of the modules would stay behind. Write that use case first.
      disableOrganizationDeletion: true,
      requireEmailVerificationOnInvitation: true,
    }),
  ],
  databaseHooks: {
    session: {
      create: {
        before: async <Session extends { userId: string }>(session: Session) => ({
          data: { ...session, activeOrganizationId: await firstWorkspace(connection, session.userId) },
        }),
      },
    },
  },
});

/**
 * The rows the user of a session may see: those of the workspace the session
 * is in, while the user belongs to it. Both are read from stored rows, and
 * nothing in a request can name a tenant.
 */
export async function scopeOf(
  connection: Connection,
  { session }: { session: { userId: string; activeOrganizationId?: string | null } },
): Promise<Scope | undefined> {
  const { userId, activeOrganizationId } = session;
  if (!activeOrganizationId) return undefined;
  const [found] = await connection
    .select({ tenantId: member.organizationId })
    .from(member)
    .where(and(eq(member.userId, userId), eq(member.organizationId, activeOrganizationId)));
  return found;
}

async function firstWorkspace(connection: Connection, userId: string): Promise<string> {
  const [known] = await firstOf(connection, userId);
  if (known) return known.id;
  return connection.transaction(async (transaction) => {
    const [owner] = await transaction.select({ name: user.name }).from(user).where(eq(user.id, userId));
    // The id follows from the user, so that of two sign-ins at once one waits
    // for the other here.
    for (let number = 1; ; number += 1) {
      const id = number === 1 ? userId : `${userId}-${number}`;
      const createdAt = new Date();
      const made = await transaction
        .insert(organization)
        .values({ id, name: owner?.name ?? 'Workspace', slug: id, createdAt })
        .onConflictDoNothing()
        .returning({ id: organization.id });
      if (made.length > 0) {
        await transaction.insert(member).values({ id, organizationId: id, userId, role: 'owner', createdAt });
        return id;
      }
      // It exists. Either the other sign-in made it, or the user founded it
      // and was removed since: then it is not theirs any more.
      const [joined] = await firstOf(transaction, userId);
      if (joined) return joined.id;
    }
  });
}

const firstOf = (connection: Connection, userId: string) =>
  connection
    .select({ id: member.organizationId })
    .from(member)
    .where(eq(member.userId, userId))
    .orderBy(asc(member.createdAt), asc(member.id))
    .limit(1);
