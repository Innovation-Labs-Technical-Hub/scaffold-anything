import { afterAll, beforeAll, expect, test } from 'vitest';
import { connect, refuseStrongRole } from './connection.ts';
import {
  asc,
  count,
  defineTable,
  desc,
  eq,
  inArray,
  instant,
  integer,
  jsonb,
  sum,
  text,
  UniqueViolation,
  uuid,
} from './index.ts';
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
const notes = defineTable('notes', { id: uuid().notNull(), about: jsonb().notNull() }, { key: ['id'] });

let testing: Awaited<ReturnType<typeof createTestDatabase>>;
beforeAll(async () => {
  testing = await createTestDatabase({ tables: { shelves, books, notes } });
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
    // Other tests keep books too.
    where: inArray(books.shelfId, [attic.id, cellar.id]),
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

test('an expression cannot be changed, and one from elsewhere is refused', async () => {
  const { database } = testing;
  const condition = eq(shelves.room, 'x') as unknown as { queryChunks: { value: string[] }[] };
  expect(() => condition.queryChunks.pop()).toThrow(TypeError);
  expect(() => condition.queryChunks[0]?.value.push('or true')).toThrow(TypeError);
  expect(() => Object.assign(shelves.room, { name: 'other' })).toThrow(TypeError);
  const forged = Object.assign(Object.create(Object.getPrototypeOf(condition)), {
    queryChunks: ['true'],
  });
  const refusal = 'takes only columns and the expressions';
  await expect(database.list(shelves, { where: forged, limit: 1 })).rejects.toThrow(refusal);
  await expect(database.find(shelves, forged)).rejects.toThrow(refusal);
  await expect(database.list(shelves, { orderBy: [forged], limit: 1 })).rejects.toThrow(refusal);
  await expect(database.select({ fields: { forged }, from: shelves, limit: 1 } as never)).rejects.toThrow(
    refusal,
  );
});

test('what looks like SQL is a value among others', async () => {
  const { database } = testing;
  const raw = eq(shelves.room, 'x');
  await expect(database.insert(shelves, { ...shelf('y'), room: raw } as never)).rejects.toThrow();
  const wrapper = { getSQL: () => raw };
  expect(() => eq(shelves.room, wrapper as never)).toThrow();
  const list = database.list(shelves, { limit: '1; select 1' as never });
  await expect(list).rejects.toThrow('say how many rows');
});

test('an expression can be converted and named, and what comes out is closed too', async () => {
  const { database } = testing;
  const den = await database.insert(shelves, shelf('den'));
  for (const title of ['One', 'Two']) await database.insert(books, book(den.id, title));
  const pages = sum(books.pages).mapWith(Number).as('all_pages');
  const totals = database.select({
    fields: { pages },
    from: books,
    where: eq(books.shelfId, den.id),
    orderBy: [desc(pages)],
    limit: 1,
  });
  expect(await totals).toEqual([{ pages: 200 }]);
  expect(Object.isFrozen(pages)).toBe(true);
});

test('a value of a JSON column is stored in its own form', async () => {
  const { database } = testing;
  const price = { amount: 5, toJSON: () => ({ cents: 500 }) };
  const note = await database.insert(notes, { id: crypto.randomUUID(), about: { price, tags: ['a'] } });
  expect(note.about).toEqual({ price: { cents: 500 }, tags: ['a'] });
});

test('a table the service does not list is refused, also under a name it knows', async () => {
  const again = defineTable('shelves', { id: uuid().notNull() }, { key: ['id'] });
  await expect(testing.database.list(again, { limit: 1 })).rejects.toThrow(
    'does not list this table shelves',
  );
  const joined = { fields: { id: again.id }, from: shelves, join: [{ table: again, on: undefined }] };
  await expect(testing.database.select({ ...joined, limit: 1 })).rejects.toThrow('does not list this table');
});

test('a default that code computes is refused, where it would be written past the door', () => {
  const table = () => defineTable('wrong', { id: text().$defaultFn(() => 'x') }, { key: ['id'] });
  expect(table).toThrow('wrong.id: compute the value in a use case');
});

test('a key on a column is refused, where it would escape the rules of the table', () => {
  const table = () => defineTable('wrong', { id: uuid().primaryKey() }, { key: ['id'] });
  expect(table).toThrow('wrong.id: declare keys in the rules of the table');
});

test('the role of the owner is too strong for the service', async () => {
  await expect(refuseStrongRole(testing.connection)).resolves.toBeUndefined();
  const owner = connect({ url: testing.urls.admin });
  await expect(refuseStrongRole(owner.connection)).rejects.toThrow('Use the role that');
  // Also when it is strong only through another role.
  const role = new URL(testing.urls.service).username;
  await owner.connection.execute(`grant ${new URL(testing.urls.admin).username} to ${role}`);
  await expect(refuseStrongRole(testing.connection)).rejects.toThrow('Use the role that');
  await owner.connection.execute(`revoke ${new URL(testing.urls.admin).username} from ${role}`);
  await owner.close();
});
