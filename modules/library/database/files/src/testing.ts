// A database of its own for each test file, on the PostgreSQL server that
// TEST_DATABASE_URL names. Without it, the one of `docker compose up`.

import { generateDrizzleJson, generateMigration } from 'drizzle-kit/api';
import { Client } from 'pg';
import type { Connection } from './connection.ts';
import { CASING, connect, refuseStrongRole } from './connection.ts';
import type { Database } from './door.ts';
import { openDatabase } from './door.ts';
import { allowService, migrateDatabase } from './migrate.ts';
import { protectTables } from './scope.ts';
import { testScope } from './testing-scope.ts';

const SERVER = 'postgres://postgres:postgres@127.0.0.1:5432/postgres';

export interface TestDatabase {
  /** As a module sees it. */
  database: Database;
  /** As the service sees it: with the rights of its role. */
  connection: Connection;
  /** For a service that connects by itself. */
  urls: { admin: string; service: string };
  /** Removes the database and its role. */
  drop(): Promise<void>;
}

/** The tables as `tables.ts` declares them, or as the migrations of a service make them. */
export type TestTables = { tables: Record<string, unknown> } | { migrations: string };

export async function createTestDatabase(source: TestTables): Promise<TestDatabase> {
  const server = process.env.TEST_DATABASE_URL ?? SERVER;
  const name = `test_${crypto.randomUUID().replaceAll('-', '')}`;
  await onServer(server, `create database ${name}`);
  const admin = new URL(server);
  admin.pathname = `/${name}`;
  const service = new URL(admin);
  service.username = `${name}_service`;
  service.password = 'only-for-this-test';
  const urls = { admin: admin.href, service: service.href };
  if ('migrations' in source) {
    await migrateDatabase({ adminUrl: urls.admin, serviceUrl: urls.service, folder: source.migrations });
  } else {
    await declare(source.tables, urls);
  }
  const { connection, close } = connect({ url: urls.service, max: 4 });
  // What a stronger role proves about the rights of the service is nothing.
  await refuseStrongRole(connection);
  return {
    database: openDatabase(connection, testScope, 'tables' in source ? source.tables : {}),
    connection,
    urls,
    drop: async () => {
      await close();
      await onServer(server, `drop database ${name} with (force)`, `drop role ${name}_service`);
    },
  };
}

async function declare(tables: Record<string, unknown>, urls: TestDatabase['urls']) {
  const nothing = generateDrizzleJson({});
  const statements = await generateMigration(
    nothing,
    generateDrizzleJson(tables, nothing.id, undefined, CASING),
  );
  const client = new Client({ connectionString: urls.admin });
  await client.connect();
  try {
    for (const statement of statements) await client.query(statement);
    await protectTables(client);
    await allowService(client, urls.service);
  } finally {
    await client.end();
  }
}

async function onServer(url: string, ...statements: string[]) {
  const client = new Client({ connectionString: url, connectionTimeoutMillis: 5_000 });
  try {
    await client.connect();
  } catch (cause) {
    throw new Error('The tests need PostgreSQL: run `docker compose up --detach`.', { cause });
  }
  try {
    for (const statement of statements) await client.query(statement);
  } finally {
    await client.end();
  }
}
