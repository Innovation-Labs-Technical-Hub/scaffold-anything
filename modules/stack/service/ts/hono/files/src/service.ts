import { connect, openDatabase, refuseStrongRole } from '@repo/database/service';
import { systemClock } from '@repo/kernel';
import { createApp } from './app.ts';
import type { Config } from './config.ts';
import { createIdentity } from './identity/identity.ts';
import type { Mailer } from './identity/mail.ts';
import type { Log } from './log.ts';
import { aboutError } from './log.ts';
import * as tables from './schema.ts';

/** The header in which this service keeps the address of the client. */
const ADDRESS = 'x-client-address';

export interface ServiceNeeds {
  config: Pick<Config, 'DATABASE_URL' | 'AUTH_SECRET' | 'WEB_ORIGIN' | 'APP_ORIGINS' | 'CLIENT_IP_HEADER'>;
  mailer: Mailer;
  log: Log;
  /** Told about work that goes on after an answer, such as a mail on its way. */
  later?: (task: Promise<void>) => void;
}

/** Puts the service together by hand: what each part needs is an argument. */
export async function createService({ config, mailer, log, later = () => {} }: ServiceNeeds) {
  const { connection, ping, close } = connect({
    url: config.DATABASE_URL,
    onError: (error) => log('error', 'database connection lost', aboutError(error)),
  });
  try {
    await refuseStrongRole(connection);
  } catch (error) {
    await close();
    throw error;
  }
  const webOrigin = config.WEB_ORIGIN;
  const secret = config.AUTH_SECRET;
  const app = createApp({
    identity: createIdentity({ connection, secret, webOrigin, addressHeader: ADDRESS, mailer, log, later }),
    databaseFor: (scope) => openDatabase(connection, scope, tables),
    ping,
    webOrigin,
    appOrigins: config.APP_ORIGINS,
    clock: systemClock,
    log,
  });
  return {
    /** Answers a request that came from `address`, as the socket knows it. */
    fetch(request: Request, address?: string) {
      const headers = new Headers(request.headers);
      const client = config.CLIENT_IP_HEADER ? headers.get(config.CLIENT_IP_HEADER) : address;
      // Always replaced: a client can send any header it likes.
      headers.delete(ADDRESS);
      if (client) headers.set(ADDRESS, client);
      return app.fetch(new Request(request, { headers }));
    },
    close,
  };
}
