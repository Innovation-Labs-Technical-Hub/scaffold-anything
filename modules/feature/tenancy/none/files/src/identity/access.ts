import type { Connection, Scope } from '@repo/database/service';

/** What sign-in needs besides users: nothing, in a project without tenants. */
export const scoped = (_connection: Connection) => ({ plugins: [] });

/** The rows the user of a session may see. Modules narrow them to the user. */
export const scopeOf = async (_connection: Connection, _session: unknown): Promise<Scope | undefined> =>
  'every-row';
