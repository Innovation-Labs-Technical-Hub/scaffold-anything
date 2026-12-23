import { z } from 'zod';

const NEAR = new Set(['localhost', '127.0.0.1', '[::1]']);

const Origin = z
  .url({ protocol: /^https?$/ })
  .transform((url) => new URL(url))
  .refine((url) => url.protocol === 'https:' || NEAR.has(url.hostname), {
    message: 'must be https, because the session cookie travels to it; http is for localhost only',
  })
  .transform((url) => url.origin);

const Database = z.url({ protocol: /^postgres(ql)?$/ });

const Service = z.object({
  HOST: z.string().default('127.0.0.1'),
  PORT: z.coerce.number().int().min(1).max(65_535).default(3001),
  /** The database, with the role that `migrate` makes for this service. */
  DATABASE_URL: Database,
  /** Signs the session cookies. There is no default: whoever knows it can sign in as anybody. */
  AUTH_SECRET: z.string().min(32, 'needs 32 random characters or more'),
  /** Where the web app is. Requests from elsewhere change nothing. */
  WEB_ORIGIN: Origin,
  SMTP_URL: z.url({ protocol: /^smtps?$/ }),
  MAIL_FROM: z.string().min(3),
  /**
   * The header in which the proxy in front of this service puts the address of
   * the client. Only for a service that nobody reaches around that proxy.
   */
  CLIENT_IP_HEADER: z
    .string()
    .optional()
    .transform((name) => name?.toLowerCase() || undefined),
});

export type Config = z.infer<typeof Service>;

const Migration = z.object({
  /** The owner of the tables. The running service never gets this one. */
  DATABASE_ADMIN_URL: Database,
  DATABASE_URL: Database,
});

type Variables = Record<string, string | undefined>;

/** Reads the settings once, at the start, and names every one that is wrong. */
export const readConfig = (variables: Variables) => read(Service, variables);
export const readMigrationConfig = (variables: Variables) => read(Migration, variables);

function read<Schema extends z.ZodType>(schema: Schema, variables: Variables): z.output<Schema> {
  const result = schema.safeParse(variables);
  if (result.success) return result.data;
  // The names and reasons only: a value may be a secret.
  const problems = result.error.issues.map(({ path, message }) => {
    const name = path.join('.');
    return `  ${name}: ${variables[name] === undefined ? 'is missing' : message}`;
  });
  throw new Error(`The settings are not valid:\n${problems.join('\n')}`);
}
