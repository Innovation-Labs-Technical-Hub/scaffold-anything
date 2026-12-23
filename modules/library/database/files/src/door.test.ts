import { afterAll, beforeAll, expect, test } from 'vitest';
import { connect, refuseStrongRole } from './connection.ts';
import { asc, count, defineTable, eq, instant, integer, text, UniqueViolation, uuid } from './index.ts';
import { createTestDatabase } from './testing.ts';

const shelves = defineTable(
  'shelves',
  { id: uuid().notNull(), room: text().notNull(), builtAt: instant() },
  { key: ['id'], unique: [['room']] },
);
const books = defineTable(
  'books',
  { id: uuid().notNull(), shelfId: uuid().notNull(), title: text().notNull(), pages: integer() },
  { key: ['id'], indexes: [['title']], references: [{ columns: ['shelfId'], table: () => shelves }] },
);

let testing: Awaited<ReturnType<typeof createTestDatabase>>;
beforeAll(async () => {
  testing = await createTestDatabase({ tables: { shelves, books } });
});
afterAll(() => testing.drop());

const shelf = (room: string) => ({ id: crypto.randomUUID(), room, builtAt: null });
const book = (shelfId: string, title: string) => ({ id: crypto.randomUUID(), shelfId, title, pages: 100 });

test('rows come back as they were written, with the columns that were declared', async () => {
  const row = { ...shelf('hall'), builtAt: new Date('2026-01-05T08:00:00Z') };
  expect(await testing.database.insert(shelves, row)).toEqual(row);
  expect(await testing.database.find(shelves, eq(shelves.id, row.id))).toEqual(row);
});

test('tables are joined, grouped and counted', async () => {
  const { database } = testing;
  const [attic, cellar] = [shelf('attic'), shelf('cellar')];
  for (const row of [attic, cellar]) await database.insert(shelves, row);
  for (const row of [book(attic.id, 'A'), book(attic.id, 'B'), book(cellar.id, 'C')]) {
    await database.insert(books, row);
  }
  const counted = await database.select({
    fields: { room: shelves.room, books: count() },
    from: books,
    join: [{ table: shelves, on: eq(shelves.id, books.shelfId) }],
    groupBy: [shelves.room],
    orderBy: [asc(shelves.room)],
    limit: 10,
  });
  expect(counted).toEqual([
    { room: 'attic', books: 2 },
    { room: 'cellar', books: 1 },
  ]);
});

test('a row and what points to it go together', async () => {
  const { database } = testing;
  const porch = await database.insert(shelves, shelf('porch'));
  const { id } = await database.insert(books, book(porch.id, 'Gone soon'));
  expect(await database.remove(shelves, eq(shelves.id, porch.id))).toBe(1);
  expect(await database.find(books, eq(books.id, id))).toBeUndefined();
});

test('a change without a condition is refused instead of reaching every row', async () => {
  const { database } = testing;
  await expect(database.update(shelves, { room: 'x' }, undefined)).rejects.toThrow('a condition is missing');
  await expect(database.remove(shelves, undefined)).rejects.toThrow('a condition is missing');
});

test('an error names what refused, and none of the values', async () => {
  const { database } = testing;
  await database.insert(shelves, shelf('a private room'));
  const error = await database.insert(shelves, shelf('a private room')).catch((e: unknown) => e);
  expect(error).toBeInstanceOf(UniqueViolation);
  expect(error).toMatchObject({ code: '23505', table: 'shelves' });
  const { message, stack, cause } = error as Error;
  expect([message, stack, String(cause)].join()).not.toContain('a private room');
});

test('a transaction happens as a whole or not at all', async () => {
  const { database } = testing;
  const work = database.transaction(async (inside) => {
    await inside.insert(shelves, shelf('garage'));
    expect(await inside.find(shelves, eq(shelves.room, 'garage'))).toBeDefined();
    throw new Error('changed my mind');
  });
  await expect(work).rejects.toThrow('changed my mind');
  expect(await database.find(shelves, eq(shelves.room, 'garage'))).toBeUndefined();
});

test('a key on a column is refused, where it would escape the rules of the table', () => {
  const table = () => defineTable('wrong', { id: uuid().primaryKey() }, { key: ['id'] });
  expect(table).toThrow('wrong.id: declare keys in the rules of the table');
});

test('the role of the owner is too strong for the service', async () => {
  await expect(refuseStrongRole(testing.connection)).resolves.toBeUndefined();
  const owner = connect({ url: testing.urls.admin });
  await expect(refuseStrongRole(owner.connection)).rejects.toThrow('Use the role that');
  await owner.close();
});
