import { z } from 'zod';

const Environment = z.object({
  HOST: z.string().default('127.0.0.1'),
  PORT: z.coerce.number().int().min(1).max(65_535).default(3001),
});

export type Config = z.infer<typeof Environment>;

/** Reads the settings once, at the start, and names every one that is wrong. */
export function readConfig(environment: Record<string, string | undefined>): Config {
  const read = Environment.safeParse(environment);
  if (read.success) return read.data;
  // The names and reasons only: a value may be a secret.
  const problems = read.error.issues.map((issue) => `  ${issue.path.join('.')}: ${issue.message}`);
  throw new Error(`The settings of the service are not valid:\n${problems.join('\n')}`);
}
