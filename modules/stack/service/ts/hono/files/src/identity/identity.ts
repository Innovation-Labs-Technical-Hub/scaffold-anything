import { drizzleAdapter } from '@better-auth/drizzle-adapter';
import type { Connection, Scope } from '@repo/database/service';
import { PASSWORD_LENGTH, product } from '@repo/sample-service-contract';
import { betterAuth } from 'better-auth';
import type { Log } from '../log.ts';
import { aboutError } from '../log.ts';
import { scoped, scopeOf } from './access.ts';
import { accountHooks, forgetResetLinks } from './account-rules.ts';
import type { Mailer } from './mail.ts';
import { mails } from './mail.ts';
import * as tables from './tables.ts';

/** Who asks, and which rows they may see at all: none, without a scope. */
export interface Actor {
  userId: string;
  scope: Scope | undefined;
}

export interface Identity {
  /** Answers everything below `/api/auth/`. */
  handle(request: Request): Promise<Response>;
  /** The user of a valid session, read from the database every time. */
  actorOf(headers: Headers): Promise<Actor | undefined>;
}

export interface IdentityNeeds {
  connection: Connection;
  secret: string;
  webOrigin: string;
  /** Holds the address of the client, and no client can set it. */
  addressHeader: string;
  mailer: Mailer;
  log: Log;
  /** Gets the work that goes on after an answer. */
  later: (task: Promise<void>) => void;
}

export function createIdentity(needs: IdentityNeeds): Identity {
  const { connection, secret, webOrigin, addressHeader, mailer, log, later } = needs;
  const auth = betterAuth({
    ...scoped(connection),
    hooks: accountHooks(connection),
    appName: product.name,
    // The browser knows only the web app, which passes `/api/` on to here.
    baseURL: webOrigin,
    basePath: '/api/auth',
    trustedOrigins: [webOrigin],
    secret,
    database: drizzleAdapter(connection, { provider: 'pg', schema: tables, transaction: true }),
    emailAndPassword: {
      enabled: true,
      minPasswordLength: PASSWORD_LENGTH.min,
      maxPasswordLength: PASSWORD_LENGTH.max,
      // Without this, anybody can sign up with the address of somebody else,
      // and the answer tells who has an account.
      requireEmailVerification: true,
      revokeSessionsOnPasswordReset: true,
      onPasswordReset: ({ user }) => forgetResetLinks(connection, user.id),
      sendResetPassword: ({ user, url }) => mailer.send(mails.resetPassword(user.email, url)),
      onExistingUserSignUp: ({ user }) => mailer.send(mails.signUpAgain(user.email, webOrigin)),
    },
    emailVerification: {
      sendOnSignUp: true,
      sendOnSignIn: true,
      autoSignInAfterVerification: true,
      sendVerificationEmail: ({ user, url }) => mailer.send(mails.confirm(user.email, url)),
    },
    // In the database, so that several instances count together.
    rateLimit: { enabled: true, storage: 'database' },
    advanced: {
      // This is the default, except where the library finds a test: said here, the
      // tests see the same refusals as everybody else.
      disableOriginCheck: false,
      ipAddress: { ipAddressHeaders: [addressHeader] },
      useSecureCookies: webOrigin.startsWith('https:'),
      // An answer that waits for the mail would tell whether an account exists.
      backgroundTasks: {
        handler: (task) => {
          later(
            task.then(
              () => undefined,
              (error: unknown) => log('error', 'mail not sent', aboutError(error)),
            ),
          );
        },
      },
    },
    logger: {
      // The first line only, and no arguments: the rest can hold values.
      log: (level, message) =>
        log(level === 'debug' ? 'info' : level, 'auth', { message: firstLine(message) }),
    },
    telemetry: { enabled: false },
  });
  return {
    handle: (request) => auth.handler(request),
    async actorOf(headers) {
      // Only the answer of `/api/auth/get-session` can carry a new cookie, so only
      // that route extends a session.
      const session = await auth.api.getSession({ headers, query: { disableRefresh: true } });
      if (!session) return undefined;
      return { userId: session.user.id, scope: await scopeOf(connection, session) };
    },
  };
}

const firstLine = (text: string) => text.split('\n', 1)[0];
