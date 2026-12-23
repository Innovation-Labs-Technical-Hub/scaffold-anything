import { z } from 'zod';

/** Every error, in the form of RFC 9457. */
export const Problem = z
  .object({
    title: z.string(),
    status: z.number().int(),
    /** Stable, for a client to act on or to translate. */
    code: z.string(),
    /** The fields that are not valid, when that is the reason. */
    fields: z.array(z.object({ path: z.string(), message: z.string() })).optional(),
  })
  .meta({ id: 'Problem' });
export type Problem = z.infer<typeof Problem>;

/** The refusals of a route for its description: a status and when it happens. */
export function refusals<Status extends number>(reasons: Record<Status, string>) {
  const described = Object.entries<string>(reasons).map(([status, description]) => [
    status,
    { description, content: { 'application/problem+json': { schema: Problem } } },
  ]);
  return Object.fromEntries(described) as Record<
    Status,
    { description: string; content: { 'application/problem+json': { schema: typeof Problem } } }
  >;
}
