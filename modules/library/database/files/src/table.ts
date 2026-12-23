import type { PgColumnBuilderBase, PgTable } from 'drizzle-orm/pg-core';
import { timestamp } from 'drizzle-orm/pg-core';

/** A moment in time. Always with its time zone, so that no reader has to guess it. */
export const instant = () => timestamp({ withTimezone: true, mode: 'date' });

export type Columns = Record<string, PgColumnBuilderBase>;

/** What a table has besides its columns. */
export interface TableRules<Names extends string> {
  /** The columns that name one row. */
  key: readonly [Names, ...Names[]];
  /** Sets of columns that no two rows share. */
  unique?: readonly (readonly [Names, ...Names[]])[];
  /** Sets of columns to search by. */
  indexes?: readonly (readonly [Names, ...Names[]])[];
  /** Rows of this module's own tables that a row points to. They go together. */
  references?: readonly Reference<Names>[];
}

export interface Reference<Names extends string> {
  columns: readonly [Names, ...Names[]];
  /** A function, because the other table may be declared further down. */
  table: () => PgTable;
}

/**
 * Keys belong to the rules of a table, where the scope is added to them. On a
 * column they would be declared without it. A default that code computes would
 * be written past the door.
 */
export function refuseRulesOnColumns(table: string, columns: Columns) {
  for (const [name, builder] of Object.entries(columns)) {
    const { config, foreignKeyConfigs } = builder as unknown as {
      config: { primaryKey: boolean; isUnique: boolean; defaultFn?: unknown; onUpdateFn?: unknown };
      foreignKeyConfigs?: unknown[];
    };
    if (config.primaryKey || config.isUnique || foreignKeyConfigs?.length) {
      throw new Error(`${table}.${name}: declare keys in the rules of the table, not on the column`);
    }
    if (config.defaultFn || config.onUpdateFn) {
      throw new Error(`${table}.${name}: compute the value in a use case, not in the column`);
    }
  }
}
