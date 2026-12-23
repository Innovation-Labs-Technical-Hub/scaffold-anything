import { withoutValues } from '@repo/database/service';

/** One line of JSON per event. No request bodies, addresses or names of people. */
export type Log = (
  level: 'info' | 'warn' | 'error',
  event: string,
  details?: Record<string, string | number | undefined>,
) => void;

export const consoleLog: Log = (level, event, details = {}) =>
  console[level](JSON.stringify({ time: new Date().toISOString(), level, event, ...details }));

/** What the log may hold about an error. */
export function aboutError(error: unknown) {
  const safe = withoutValues(error);
  return safe instanceof Error ? { error: safe.message, stack: safe.stack } : { error: 'not an error' };
}
