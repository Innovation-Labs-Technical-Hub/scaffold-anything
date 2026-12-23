// Which rows a database shows. This project has no tenants: everybody who may
// ask the service at all shares one set of rows, and a module decides with
// the id of the user what belongs to whom.

import type { SQL } from 'drizzle-orm';
import { getTableColumns, getTableName } from 'drizzle-orm';
import type { PgColumn, PgTable } from 'drizzle-orm/pg-core';
import { foreignKey, getTableConfig, index, pgTable, primaryKey, uniqueIndex } from 'drizzle-orm/pg-core';
import type { Client } from 'pg';
import type { Connection } from './connection.ts';
import { keepTable } from './expressions.ts';
import type { Columns, TableRules } from './table.ts';
import { refuseRulesOnColumns } from './table.ts';

export type Scope = 'every-row';

/** Declares a table of a module. */
export function defineTable<Name extends string, Own extends Columns>(
  name: Name,
  columns: Own,
  rules: TableRules<keyof Own & string>,
) {
  refuseRulesOnColumns(name, columns);
  const table = pgTable(name, columns, (self) => {
    const all = self as unknown as Record<string, PgColumn>;
    const pick = (names: readonly string[]) => names.map((n) => all[n]) as [PgColumn, ...PgColumn[]];
    const called = (names: readonly string[]) => [name, ...names].join('_');
    return [
      primaryKey({ columns: pick(rules.key) }),
      ...(rules.unique ?? []).map((names) => uniqueIndex(`${called(names)}_unique`).on(...pick(names))),
      ...(rules.indexes ?? []).map((names) => index(`${called(names)}_index`).on(...pick(names))),
      ...(rules.references ?? []).map(({ columns: from, table }) =>
        foreignKey({ columns: pick(from), foreignColumns: keyOf(table()) }).onDelete('cascade'),
      ),
    ];
  });
  return keepTable(table);
}

function keyOf(table: PgTable): [PgColumn, ...PgColumn[]] {
  const [key] = getTableConfig(table).primaryKeys;
  if (!key) throw new Error(`${getTableName(table)} has no key to point to`);
  return key.columns as unknown as [PgColumn, ...PgColumn[]];
}

/** The condition for the rows of a table that this scope shows. */
export const rowsOf = (_table: PgTable, _scope: Scope, where: SQL | undefined) => where;

/** The values of a new or changed row, with those the scope decides. */
export const stamp = (_table: PgTable, _scope: Scope, values: object): object => values;

/** The columns a module sees. */
export const columnsOf = (table: PgTable) => getTableColumns(table);

type Work<Result> = (connection: Connection) => Promise<Result>;

/** Runs one statement in the scope. */
export const perStatement = <Result>(connection: Connection, _scope: Scope, work: Work<Result>) =>
  work(connection);

/** Runs several statements in the scope, all or nothing. */
export const inTransaction = <Result>(connection: Connection, _scope: Scope, work: Work<Result>) =>
  connection.transaction(work);

/** What a migration has to do to the tables after it: without tenants, nothing. */
export const protectTables = async (_client: Client) => {};
