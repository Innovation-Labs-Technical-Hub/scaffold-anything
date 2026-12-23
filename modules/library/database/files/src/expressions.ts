// What a module can say to the database. Drizzle would take SQL written as
// text, in many forms. The door takes only what was made here, and nobody can
// change that afterwards.

import * as drizzle from 'drizzle-orm';
import type { PgTable } from 'drizzle-orm/pg-core';

const made = new WeakSet<object>();

type Make = (...operands: never[]) => object | undefined;

/** The same function, for operands that are columns, expressions or values. */
function closed<Function_ extends Make>(make: Function_): Function_ {
  const closedMake = (...operands: never[]) => {
    const expression = make(...(operands.map(operand) as never[]));
    return expression && keep(expression);
  };
  return closedMake as Function_;
}

export const and = closed(drizzle.and);
export const asc = closed(drizzle.asc);
export const avg = closed(drizzle.avg);
export const between = closed(drizzle.between);
export const count = closed(drizzle.count);
export const desc = closed(drizzle.desc);
export const eq = closed(drizzle.eq);
export const gt = closed(drizzle.gt);
export const gte = closed(drizzle.gte);
export const ilike = closed(drizzle.ilike);
export const inArray = closed(drizzle.inArray);
export const isNotNull = closed(drizzle.isNotNull);
export const isNull = closed(drizzle.isNull);
export const like = closed(drizzle.like);
export const lt = closed(drizzle.lt);
export const lte = closed(drizzle.lte);
export const max = closed(drizzle.max);
export const min = closed(drizzle.min);
export const ne = closed(drizzle.ne);
export const not = closed(drizzle.not);
export const notInArray = closed(drizzle.notInArray);
export const or = closed(drizzle.or);
export const sum = closed(drizzle.sum);

/** Remembers a table and its columns, and fixes them. */
export function keepTable<Table extends PgTable>(table: Table): Table {
  const columns = drizzle.getTableColumns(table);
  for (const column of Object.values(columns)) made.add(Object.freeze(column));
  Object.freeze(columns);
  Object.freeze(table);
  return table;
}

/** A copy that holds data and nothing else: no methods, and no class that Drizzle knows. */
export const dataOf = <Value>(value: Value): Value => structuredClone(value);

/** Fails for anything this file did not make. */
export function known<Expression extends object | undefined>(expression: Expression): Expression {
  if (expression === undefined || made.has(expression)) return expression;
  throw new Error('the database takes only columns and the expressions of @repo/database');
}

const operand = (value: unknown) =>
  typeof value === 'object' && value && made.has(value) ? value : dataOf(value);

function keep(expression: object): object {
  freeze(expression);
  made.add(expression);
  return expression;
}

/** An expression is a tree of texts, values, columns and further expressions. */
function freeze(part: unknown): void {
  if (typeof part !== 'object' || part === null || Object.isFrozen(part)) return;
  Object.freeze(part);
  if (Array.isArray(part)) part.forEach(freeze);
  if (drizzle.is(part, drizzle.SQL)) freeze(part.queryChunks);
  if (drizzle.is(part, drizzle.StringChunk)) freeze(part.value);
}
