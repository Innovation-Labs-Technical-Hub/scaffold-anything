// Which rows a database shows: those of one tenant. Two walls stand between
// tenants. This file adds the tenant to every key, condition and row; and the
// policies it declares make PostgreSQL refuse the rows of others to the role
// of the service, also when a condition is missing here.

import type { SQL } from 'drizzle-orm';
import { and, eq, getTableColumns, getTableName, sql } from 'drizzle-orm';
import type { PgColumn, PgTable } from 'drizzle-orm/pg-core';
import {
  foreignKey,
  getTableConfig,
  index,
  pgPolicy,
  pgTable,
  primaryKey,
  text,
  uniqueIndex,
} from 'drizzle-orm/pg-core';
import type { Client } from 'pg';
import type { Connection } from './connection.ts';
import { keepTable } from './expressions.ts';
import type { Columns, TableRules } from './table.ts';
import { refuseRulesOnColumns } from './table.ts';

export interface Scope {
  readonly tenantId: string;
}

const plain = <Name extends string, Own extends Columns>(name: Name, columns: Own) => pgTable(name, columns);

/**
 * Declares a table of a module. The tenant is added to its key, to what is
 * unique, to its indexes and to its references. The type does not show the
 * column: a module neither reads nor writes it.
 */
export function defineTable<Name extends string, Own extends Columns>(
  name: Name,
  columns: Own,
  rules: TableRules<keyof Own & string>,
) {
  refuseRulesOnColumns(name, columns);
  if ('tenantId' in columns) throw new Error(`${name}.tenantId: this column is added to every table`);
  const table = pgTable(name, { tenantId: text().notNull(), ...columns }, (self) => {
    const all = self as unknown as Record<string, PgColumn>;
    const pick = (names: readonly string[]) =>
      ['tenantId', ...names].map((n) => all[n]) as [PgColumn, ...PgColumn[]];
    const called = (names: readonly string[]) => [name, ...names].join('_');
    const ofTheTenant = sql`tenant_id = nullif(current_setting('app.tenant_id', true), '')`;
    return [
      primaryKey({ columns: pick(rules.key) }),
      ...(rules.unique ?? []).map((names) => uniqueIndex(`${called(names)}_unique`).on(...pick(names))),
      ...(rules.indexes ?? []).map((names) => index(`${called(names)}_index`).on(...pick(names))),
      ...(rules.references ?? []).map(({ columns: from, table: to }) =>
        foreignKey({ columns: pick(from), foreignColumns: keyOf(to()) }).onDelete('cascade'),
      ),
      pgPolicy(`${name}_tenant`, { using: ofTheTenant, withCheck: ofTheTenant }),
    ];
  });
  return keepTable(table) as unknown as ReturnType<typeof plain<Name, Own>>;
}

function keyOf(table: PgTable): [PgColumn, ...PgColumn[]] {
  const [key] = getTableConfig(table).primaryKeys;
  if (!key) throw new Error(`${getTableName(table)} has no key to point to`);
  return key.columns as unknown as [PgColumn, ...PgColumn[]];
}

function tenantOf(table: PgTable): PgColumn {
  const { tenantId } = getTableColumns(table) as Record<string, PgColumn>;
  if (!tenantId) throw new Error(`${getTableName(table)} was not declared with defineTable`);
  return tenantId;
}

/** The condition for the rows of a table that this scope shows. */
export const rowsOf = (table: PgTable, { tenantId }: Scope, where: SQL | undefined) =>
  and(eq(tenantOf(table), tenantId), where);

/** The values of a new or changed row, with those the scope decides. */
export const stamp = (table: PgTable, { tenantId }: Scope, values: object): object => {
  tenantOf(table);
  return { ...values, tenantId };
};

/** The columns a module sees. */
export function columnsOf(table: PgTable) {
  const { tenantId: _, ...columns } = getTableColumns(table) as Record<string, PgColumn>;
  return columns;
}

type Work<Result> = (connection: Connection) => Promise<Result>;

/** Runs statements in the scope, all or nothing. */
export const inTransaction = <Result>(connection: Connection, scope: Scope, work: Work<Result>) =>
  connection.transaction(async (transaction) => {
    if (!scope.tenantId) throw new Error('a scope needs a tenant');
    // Ends with the transaction, so the next user of the connection starts without it.
    await transaction.execute(sql`select set_config('app.tenant_id', ${scope.tenantId}, true)`);
    return work(transaction);
  });

/** One statement needs a transaction too: only there does the database know the tenant. */
export const perStatement = inTransaction;

/**
 * What a migration has to do to the tables after it: apply the policies also
 * to their owner, and fail when a table of tenants has none.
 */
export async function protectTables(client: Client) {
  const { rows } = await client.query<{ name: string; is_protected: boolean }>(`
    select quote_ident(relname) as name,
      relrowsecurity and exists (select from pg_policy where polrelid = pg_class.oid) as is_protected
    from pg_class
    where relnamespace = 'public'::regnamespace and relkind in ('r', 'p') and exists (
      select from pg_attribute where attrelid = pg_class.oid and attname = 'tenant_id'
    )`);
  for (const { name, is_protected } of rows) {
    if (!is_protected) throw new Error(`the table ${name} has tenants and no policy`);
    await client.query(`alter table public.${name} force row level security`);
  }
}
