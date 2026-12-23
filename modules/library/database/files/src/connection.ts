import type { ExtractTablesWithRelations } from 'drizzle-orm';
import { sql } from 'drizzle-orm';
import type { NodePgQueryResultHKT } from 'drizzle-orm/node-postgres';
import { drizzle } from 'drizzle-orm/node-postgres';
import type { PgDatabase } from 'drizzle-orm/pg-core';
import { Pool } from 'pg';

type NoRelations = Record<string, never>;

/** A raw connection. It sees every row its role may see; modules never get one. */
export type Connection = PgDatabase<
  NodePgQueryResultHKT,
  NoRelations,
  ExtractTablesWithRelations<NoRelations>
>;

/** How a column that is `createdAt` in code is called in the database: `created_at`. */
export const CASING = 'snake_case';

export interface Connected {
  connection: Connection;
  /** Fails when the database does not answer. */
  ping(): Promise<void>;
  close(): Promise<void>;
}

export interface ConnectOptions {
  url: string;
  /** Connections held open at most. */
  max?: number;
  /** Told about a connection that broke while nobody used it. */
  onError?: (error: Error) => void;
}

export function connect({ url, max = 10, onError = () => {} }: ConnectOptions): Connected {
  const pool = new Pool({
    connectionString: url,
    max,
    connectionTimeoutMillis: 5_000,
    // A statement that runs longer is a defect, and must not hold a connection.
    statement_timeout: 15_000,
    idle_in_transaction_session_timeout: 15_000,
  });
  let isClosing = false;
  // Without a listener, a restart of the database would end this process.
  pool.on('error', (error) => {
    if (!isClosing) onError(error);
  });
  const connection = drizzle(pool, { casing: CASING });
  return {
    connection,
    ping: async () => {
      await connection.execute(sql`select 1`);
    },
    close: () => {
      isClosing = true;
      return pool.end();
    },
  };
}

/**
 * Fails when the role could ignore row-level security or change tables. The
 * service must not run with the rights that its migrations need.
 */
export async function refuseStrongRole(connection: Connection) {
  // Its own rights, and those of every role it could take on.
  const { rows } = await connection.execute<{ strong: boolean }>(sql`
    select exists (
      select from pg_roles where pg_has_role(current_user, oid, 'member') and (
        rolsuper or rolbypassrls or exists (
          select from pg_class where relowner = pg_roles.oid and relkind in ('r', 'p')
        )
      )
    ) as strong`);
  if (rows[0]?.strong !== false) {
    throw new Error(
      'The role in DATABASE_URL is a superuser, bypasses row-level security or owns tables. ' +
        'Use the role that `bun run migrate` makes for the service.',
    );
  }
}
