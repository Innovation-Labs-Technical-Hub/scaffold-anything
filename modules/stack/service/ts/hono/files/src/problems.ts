import { DatabaseError } from '@repo/database';
import type { RefusalKind } from '@repo/kernel';
import { Refusal } from '@repo/kernel';
import type { Problem } from '@repo/sample-service-contract';
import type { Context } from 'hono';
import { HTTPException } from 'hono/http-exception';
import { z } from 'zod';
import type { Log } from './log.ts';
import { aboutError } from './log.ts';

const STATUS: Record<RefusalKind, number> = { invalid: 400, 'not-found': 404, conflict: 409 };

const TITLES: Record<number, string> = {
  400: 'The request is not valid',
  401: 'Sign in first',
  403: 'This is not allowed',
  404: 'There is no such thing',
  409: 'This does not fit the current state',
  413: 'The request is too large',
};

export function problem(status: number, code: string, fields?: Problem['fields']): Response {
  const title = TITLES[status] ?? 'Something went wrong';
  const body: Problem = { title, status, code, ...(fields && { fields }) };
  const headers = { 'content-type': 'application/problem+json', 'cache-control': 'no-store' };
  return new Response(JSON.stringify(body), { status, headers });
}

/** What PostgreSQL says about a text it cannot hold, such as one with a zero byte. */
const NOT_A_TEXT = '22021';

/** Rules explain themselves. A defect goes to the log, and callers learn nothing about it. */
export const answerError = (log: Log) => (error: unknown, c: Context) => {
  if (error instanceof Refusal) return problem(STATUS[error.kind], error.code);
  if (error instanceof z.ZodError) {
    const fields = error.issues.map(({ path, message }) => ({ path: path.join('.'), message }));
    return problem(400, 'not-valid', fields);
  }
  if (error instanceof DatabaseError && error.code === NOT_A_TEXT) return problem(400, 'not-valid');
  if (error instanceof HTTPException) return problem(error.status, 'request');
  log('error', 'request failed', { method: c.req.method, ...aboutError(error) });
  return problem(500, 'internal');
};
