import { readdir, readFile } from 'node:fs/promises';
import { CASING } from '@repo/database/service';
import { createClient } from '@repo/sample-service-contract';
import { generateDrizzleJson, generateMigration } from 'drizzle-kit/api';
import { getTableName, is } from 'drizzle-orm';
import { PgTable } from 'drizzle-orm/pg-core';
import { expect, test } from 'vitest';
import { describeApi } from './modules.ts';
import * as schema from './schema.ts';

const read = async (path: string) => JSON.parse(await readFile(new URL(path, import.meta.url), 'utf8'));

test('contracts/openapi describes the routes as they are', async () => {
  const written = await read('../../../contracts/openapi/sample-service.json');
  const real = JSON.parse(JSON.stringify(describeApi()));
  expect(written, 'run `bun run openapi` in services/sample-service').toEqual(real);
});

test('the contract has a call for every route, and no other', async () => {
  const called: string[] = [];
  // Calls without real arguments: the names of a path are all that matters.
  const calls = createClient(async (_shape, path, { method = 'GET' } = {}) => {
    called.push(`${method} ${path.replaceAll('any', '{id}')}`);
    return undefined as never;
  });
  for (const group of Object.values(calls)) {
    for (const call of Object.values(group) as ((...any: string[]) => Promise<unknown>)[]) await call('any');
  }
  const routes = Object.entries(describeApi().paths ?? {}).flatMap(([path, methods]) =>
    Object.keys(methods).map((method) => `${method.toUpperCase()} ${path}`),
  );
  expect(called.sort(), 'the calls are in the files of contract/src').toEqual(routes.sort());
});

test('the migrations make the tables that the code declares', async () => {
  const files = await readdir(new URL('../migrations/meta', import.meta.url));
  const latest = files
    .filter((name) => name.endsWith('_snapshot.json'))
    .sort()
    .at(-1);
  const before = await read(`../migrations/meta/${latest}`);
  const now = generateDrizzleJson(schema, before.id, undefined, CASING);
  const missing = await generateMigration(before, now);
  expect(missing, 'run `bun run migration` in services/sample-service').toEqual([]);
});

test('every table is declared once', () => {
  const names = Object.values(schema)
    .filter((entry) => is(entry, PgTable))
    .map((table) => getTableName(table));
  expect(names).toEqual([...new Set(names)]);
});
