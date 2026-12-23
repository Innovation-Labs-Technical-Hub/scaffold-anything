// Tries every table of every module from the wrong tenant. A new table is
// tried as soon as `schema.ts` lists it. Each wall is tested without the help
// of the other one.

import { fileURLToPath } from 'node:url';
import { count as rowCount, isNotNull } from '@repo/database';
import type { Connected, Connection } from '@repo/database/service';
import { connect, openDatabase } from '@repo/database/service';
import { createTestDatabase } from '@repo/database/testing';
import type { SQL } from 'drizzle-orm';
import { count, getTableColumns, getTableName, is, sql } from 'drizzle-orm';
import type { PgColumn } from 'drizzle-orm/pg-core';
import { PgTable } from 'drizzle-orm/pg-core';
import { afterAll, beforeAll, beforeEach, describe, expect, test } from 'vitest';
import * as identity from './identity/tables.ts';
import * as schema from './schema.ts';

const HERE = 'tenant-here';
const THERE = 'tenant-there';

const tables = Object.values(schema)
  .filter((entry) => is(entry, PgTable))
  .filter((table) => 'tenantId' in getTableColumns(table))
  .map((table) => ({ name: getTableName(table), table: table as PgTable }));

/** A row with any valid value in every column. */
function anyRow(table: PgTable): Record<string, unknown> {
  const value = ({ dataType, columnType, enumValues }: PgColumn) => {
    if (enumValues?.length) return enumValues[0];
    if (columnType === 'PgUUID') return crypto.randomUUID();
    if (dataType === 'date') return new Date();
    if (dataType === 'number') return 1;
    if (dataType === 'bigint') return 1n;
    if (dataType === 'boolean') return true;
    if (dataType === 'json') return {};
    return crypto.randomUUID();
  };
  const { tenantId: _, ...columns } = getTableColumns(table) as Record<string, PgColumn>;
  return Object.fromEntries(Object.entries(columns).map(([key, column]) => [key, value(column)]));
}

let testing: Awaited<ReturnType<typeof createTestDatabase>>;
let owner: Connected;
beforeAll(async () => {
  const migrations = fileURLToPath(new URL('../migrations', import.meta.url));
  testing = await createTestDatabase({ migrations });
  owner = connect({ url: testing.urls.admin, max: 2 });
});
afterAll(async () => {
  await owner.close();
  await testing.drop();
});

test('every table of a module is tried', () => {
  const names = (from: object) =>
    Object.values(from).flatMap((entry) => (is(entry, PgTable) ? [getTableName(entry)] : []));
  const ofModules = names(schema).filter((name) => !names(identity).includes(name));
  expect(tables.map(({ name }) => name)).toEqual(ofModules);
});

describe.each(tables)('$name', ({ table }) => {
  // One wall says nothing about the other one, also after a failure.
  beforeEach(async () => void (await owner.connection.delete(table)));

  const rows = async (connection: Connection, where?: SQL) => {
    const [found] = await connection.select({ rows: count() }).from(table).where(where);
    return found?.rows;
  };
  /** What a statement without any condition does, in the name of a tenant. */
  const as = <Result>(tenant: string, work: (connection: Connection) => Promise<Result>) =>
    testing.connection.transaction(async (transaction) => {
      await transaction.execute(sql`select set_config('app.tenant_id', ${tenant}, true)`);
      return work(transaction);
    });

  test('the first wall holds alone: the door adds the tenant', async () => {
    // As a superuser, whom no policy stops.
    const here = openDatabase(owner.connection, { tenantId: HERE }, schema);
    const there = openDatabase(owner.connection, { tenantId: THERE }, schema);
    const everything = isNotNull((getTableColumns(table) as Record<string, PgColumn>).tenantId as PgColumn);
    const row = anyRow(table);
    await here.insert(table, row);
    expect(await there.list(table, { limit: 10 })).toEqual([]);
    expect(await there.find(table, everything)).toBeUndefined();
    expect(await there.select({ fields: { rows: rowCount() }, from: table, limit: 1 })).toEqual([
      { rows: 0 },
    ]);
    expect(await there.update(table, anyRow(table), everything)).toEqual([]);
    expect(await there.remove(table, everything)).toBe(0);
    // A value that names a tenant changes nothing.
    await there.insert(table, { ...anyRow(table), tenantId: HERE });
    expect(await here.list(table, { limit: 10 })).toEqual([row]);
    expect(await there.remove(table, everything)).toBe(1);
    expect(await here.remove(table, everything)).toBe(1);
  });

  test('the second wall holds alone: the database refuses', async () => {
    const row = { ...anyRow(table), tenantId: HERE };
    await as(HERE, async (connection) => void (await connection.insert(table).values(row)));
    expect(await as(HERE, (connection) => rows(connection))).toBe(1);
    expect(await as(THERE, (connection) => rows(connection))).toBe(0);
    expect(await rows(testing.connection)).toBe(0);
    const changed = await as(THERE, (connection) =>
      connection.update(table).set({ tenantId: THERE } as never),
    );
    const removed = await as(THERE, (connection) => connection.delete(table));
    expect([changed.rowCount, removed.rowCount]).toEqual([0, 0]);
    const intrude = as(THERE, async (connection) => {
      await connection.insert(table).values({ ...anyRow(table), tenantId: HERE });
    });
    await expect(intrude).rejects.toMatchObject({ cause: { code: '42501' } });
    const leave = as(HERE, (connection) => connection.update(table).set({ tenantId: THERE } as never));
    await expect(leave).rejects.toMatchObject({ cause: { code: '42501' } });
    await as(HERE, (connection) => connection.delete(table));
  });
});
