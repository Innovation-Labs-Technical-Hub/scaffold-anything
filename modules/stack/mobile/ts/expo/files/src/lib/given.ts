import type { Context } from 'react';
import { createContext, use } from 'react';

/**
 * A place for what a feature needs from outside. `src/composition.ts` says what
 * is in it when the app runs, and a test says it for itself.
 */
export const place = <T>() => createContext<T | undefined>(undefined);

/** What was put there. */
export function useGiven<T>(context: Context<T | undefined>): T {
  const given = use(context);
  if (given === undefined) throw new Error('The layout of the app gives this feature nothing');
  return given;
}
