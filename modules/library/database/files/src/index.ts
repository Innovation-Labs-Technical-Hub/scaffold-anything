// The door: everything a module may use of the database. What can hold a raw
// connection or raw SQL is in `service.ts`, which modules may not import.

export { bigint, boolean, date, integer, jsonb, numeric, text, uuid } from 'drizzle-orm/pg-core';
export type { Database, ListOptions, NewRow, Row, Selection } from './door.ts';
export { DatabaseError, UniqueViolation } from './errors.ts';
export {
  and,
  asc,
  avg,
  between,
  count,
  desc,
  eq,
  gt,
  gte,
  ilike,
  inArray,
  isNotNull,
  isNull,
  like,
  lt,
  lte,
  max,
  min,
  ne,
  not,
  notInArray,
  or,
  sum,
} from './expressions.ts';
export { defineTable } from './scope.ts';
export { instant } from './table.ts';
