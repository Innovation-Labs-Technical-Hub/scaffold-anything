import type { Database } from '@repo/database';
import type { Scope } from '@repo/database/service';
import type { Clock } from '@repo/kernel';
import { Hono } from 'hono';
import { bodyLimit } from 'hono/body-limit';
import { routePath } from 'hono/route';
import { secureHeaders } from 'hono/secure-headers';
import type { Identity } from './identity/identity.ts';
import type { Log } from './log.ts';
import type { Api } from './modules.ts';
import { createRoutes, openModules } from './modules.ts';
import { answerError, problem } from './problems.ts';

export interface AppNeeds {
  identity: Identity;
  /** Opens the database for the rows of one scope. */
  databaseFor: (scope: Scope) => Database;
  /** Fails when the database does not answer. */
  ping: () => Promise<void>;
  webOrigin: string;
  clock: Clock;
  log: Log;
}

const READS = new Set(['GET', 'HEAD', 'OPTIONS']);
const LARGEST_BODY = 100 * 1024;

/** The HTTP side of the service. It gets everything it needs as arguments. */
export function createApp({ identity, databaseFor, ping, webOrigin, clock, log }: AppNeeds) {
  const app = new Hono<Api>();
  app.onError(answerError(log));
  app.notFound(() => problem(404, 'route-not-found'));

  app.use(async (c, next) => {
    const start = performance.now();
    await next();
    const ms = Math.round(performance.now() - start);
    // The pattern of the route, because the path itself holds ids.
    log('info', 'request', { method: c.req.method, route: routePath(c, -1), status: c.res.status, ms });
  });
  app.use(secureHeaders());

  app.get('/health', (c) => c.json({ status: 'ok' }));
  app.get('/ready', async (c) => {
    await ping();
    return c.json({ status: 'ready' });
  });

  app.use('/api/*', bodyLimit({ maxSize: LARGEST_BODY, onError: () => problem(413, 'too-large') }));
  app.use('/api/*', async (c, next) => {
    // A browser sends the session cookie also when another website asks it to.
    // It names that website, too, and no page can change this header.
    if (!READS.has(c.req.method) && c.req.header('origin') !== webOrigin) return problem(403, 'origin');
    c.header('cache-control', 'no-store');
    return next();
  });
  app.on(['GET', 'POST'], '/api/auth/*', (c) => identity.handle(c.req.raw));
  app.use('/api/*', async (c, next) => {
    const actor = await identity.actorOf(c.req.raw.headers);
    if (!actor) return problem(401, 'sign-in-needed');
    if (!actor.scope) return problem(403, 'no-access');
    c.set('modules', openModules({ userId: actor.userId, database: databaseFor(actor.scope), clock }));
    return next();
  });
  app.route('/', createRoutes());
  return app;
}
