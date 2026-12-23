import { drizzle } from 'drizzle-orm/node-postgres';
import { migrate } from 'drizzle-orm/node-postgres/migrator';
import { Client, escapeIdentifier, escapeLiteral } from 'pg';
import { protectTables } from './scope.ts';

export interface MigrateOptions {
  /** Connects as the owner of the tables. */
  adminUrl: string;
  /** Names the role the service runs with. It is made when it does not exist. */
  serviceUrl: string;
  /** The directory that `drizzle-kit generate` writes. */
  folder: string;
}

/** Any number, as long as everybody who migrates this database uses the same one. */
const LOCK = 7_203_118;

/**
 * Brings the tables up to date and gives the role of the service the right to
 * read and write rows, and no other. Several at once wait for each other.
 */
export async function migrateDatabase({ adminUrl, serviceUrl, folder }: MigrateOptions) {
  const client = new Client({ connectionString: adminUrl, connectionTimeoutMillis: 5_000 });
  await client.connect();
  try {
    await client.query('select pg_advisory_lock($1)', [LOCK]);
    await migrate(drizzle(client), { migrationsFolder: folder });
    await protectTables(client);
    await allowService(client, serviceUrl);
  } finally {
    // Also gives the lock back.
    await client.end();
  }
}

export async function allowService(client: Client, serviceUrl: string) {
  const url = new URL(serviceUrl);
  const name = decodeURIComponent(url.username);
  const role = escapeIdentifier(name);
  const { rows } = await client.query('select current_user as owner');
  if (rows[0]?.owner === name) throw new Error('the service needs a role of its own, not that of the owner');
  const known = await client.query('select from pg_roles where rolname = $1', [name]);
  if (known.rowCount === 0) {
    const password = escapeLiteral(decodeURIComponent(url.password));
    await client.query(
      `create role ${role} login nosuperuser nobypassrls nocreatedb nocreaterole password ${password}`,
    );
  }
  await client.query(`grant usage on schema public to ${role}`);
  await client.query(`grant select, insert, update, delete on all tables in schema public to ${role}`);
  await client.query(`grant usage on all sequences in schema public to ${role}`);
}
