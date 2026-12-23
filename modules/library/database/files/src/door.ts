import type { SQL } from 'drizzle-orm';
import { getTableName } from 'drizzle-orm';
import type { PgColumn, PgInsertValue, PgTable, PgUpdateSetSource } from 'drizzle-orm/pg-core';
import type { SelectResultFields } from 'drizzle-orm/query-builders/select.types';
import type { Connection } from './connection.ts';
import { withoutValues } from './errors.ts';
import { and, dataOf, known } from './expressions.ts';
import type { Scope } from './scope.ts';
import { columnsOf, inTransaction, perStatement, rowsOf, stamp } from './scope.ts';

export type Row<Table extends PgTable> = Table['$inferSelect'];
export type NewRow<Table extends PgTable> = Table['$inferInsert'];

type Fields = Record<string, PgColumn | SQL | SQL.Aliased>;

export interface ListOptions {
  where?: SQL | undefined;
  orderBy?: readonly (SQL | PgColumn)[];
  /** Every list has an end; the caller says where. */
  limit: number;
  offset?: number;
}

export interface Selection<Selected extends Fields> extends ListOptions {
  fields: Selected;
  from: PgTable;
  /** Tables whose rows must match. */
  join?: readonly { table: PgTable; on: SQL | undefined }[];
  groupBy?: readonly PgColumn[];
}

/**
 * The database as a module sees it: only the rows of the scope it was opened
 * for, only through these methods, and errors without values.
 */
export interface Database {
  /** Whole rows of one table. */
  list<Table extends PgTable>(table: Table, options: ListOptions): Promise<Row<Table>[]>;
  /** The one row that matches, or nothing. */
  find<Table extends PgTable>(table: Table, where: SQL | undefined): Promise<Row<Table> | undefined>;
  /** Chosen fields, also of several tables or counted. */
  select<Selected extends Fields>(selection: Selection<Selected>): Promise<SelectResultFields<Selected>[]>;
  insert<Table extends PgTable>(table: Table, row: NewRow<Table>): Promise<Row<Table>>;
  /** Changes the rows that match, and returns them. */
  update<Table extends PgTable>(
    table: Table,
    values: Partial<NewRow<Table>>,
    where: SQL | undefined,
  ): Promise<Row<Table>[]>;
  /** Removes the rows that match, and returns how many. */
  remove(table: PgTable, where: SQL | undefined): Promise<number>;
  /** All of it happens, or nothing. */
  transaction<Result>(work: (database: Database) => Promise<Result>): Promise<Result>;
}

/**
 * Opens the database for one scope. `tables` are those the service lists: a
 * module that declares a table of somebody else again gets nowhere with it.
 */
export function openDatabase(connection: Connection, scope: Scope, tables: object): Database {
  const listed = new Set<unknown>(Object.values(tables));
  const checked = <Table extends PgTable>(table: Table): Table => {
    if (listed.has(table)) return table;
    throw new Error(`the service does not list this table ${getTableName(table)} in src/schema.ts`);
  };
  return door(
    scope,
    checked,
    (work) => perStatement(connection, scope, work),
    (work) => inTransaction(connection, scope, work),
  );
}

type Run = <Result>(work: (connection: Connection) => Promise<Result>) => Promise<Result>;

type Checked = <Table extends PgTable>(table: Table) => Table;

function door(scope: Scope, checked: Checked, statement: Run, transaction: Run): Database {
  const run: Run = async (work) => {
    try {
      return await statement(work);
    } catch (error) {
      throw withoutValues(error);
    }
  };
  const list: Database['list'] = (table, { where, orderBy = [], limit, offset = 0 }) =>
    run(async (connection) => {
      const rows = await connection
        .select(columnsOf(table))
        .from(checked(table) as PgTable)
        .where(rowsOf(table, scope, known(where)))
        .orderBy(...orderBy.map(known))
        .limit(whole(limit))
        .offset(whole(offset));
      return rows as Row<typeof table>[];
    });
  return {
    list,
    find: async (table, where) => (await list(table, { where: chosen(where), limit: 1 }))[0],
    select: ({ fields, from, join = [], where, groupBy = [], orderBy = [], limit, offset = 0 }) =>
      run(async (connection) => {
        const selected = Object.fromEntries(
          Object.entries(fields).map(([name, field]) => [name, known(field)]),
        ) as typeof fields;
        const query = connection.select(selected).from(checked(from)).$dynamic();
        for (const { table, on } of join) query.innerJoin(checked(table), rowsOf(table, scope, chosen(on)));
        query.where(rowsOf(from, scope, known(where)));
        query.groupBy(...groupBy.map(known));
        query.orderBy(...orderBy.map(known));
        query.limit(whole(limit));
        query.offset(whole(offset));
        const rows = await query;
        return rows as SelectResultFields<typeof fields>[];
      }),
    insert: (table, row) =>
      run(async (connection) => {
        const rows = await connection
          .insert(checked(table) as PgTable)
          .values(stamp(table, scope, dataOf(row)) as PgInsertValue<PgTable>)
          .returning(columnsOf(table));
        return rows[0] as Row<typeof table>;
      }),
    update: (table, values, where) =>
      run(async (connection) => {
        const rows = await connection
          .update(checked(table) as PgTable)
          .set(stamp(table, scope, dataOf(values)) as PgUpdateSetSource<PgTable>)
          .where(rowsOf(table, scope, chosen(where)))
          .returning(columnsOf(table));
        return rows as Row<typeof table>[];
      }),
    remove: (table, where) =>
      run(async (connection) => {
        const { rowCount } = await connection
          .delete(checked(table))
          .where(rowsOf(table, scope, chosen(where)));
        return rowCount ?? 0;
      }),
    transaction: async (work) => {
      try {
        return await transaction((connection) =>
          work(
            door(
              scope,
              checked,
              (inner) => inner(connection),
              (inner) => connection.transaction(inner),
            ),
          ),
        );
      } catch (error) {
        throw withoutValues(error);
      }
    },
  };
}

/** Drizzle leaves out a limit that is no number, and the list would have no end. */
function whole(rows: number): number {
  if (Number.isSafeInteger(rows) && rows >= 0) return rows;
  throw new Error('say how many rows: a whole number');
}

/** `and()` of nothing is no condition at all, and would match every row. */
function chosen(where: SQL | undefined): SQL {
  const condition = and(known(where));
  if (!condition) throw new Error('say which rows: a condition is missing');
  return condition;
}
