// The service on Cloudflare Workers. Nothing may outlive a request there, so
// each one gets a service of its own; Hyperdrive keeps the connections.

import { readConfig } from './config.ts';
import { smtpMailer } from './identity/smtp-mailer.ts';
import { aboutError, consoleLog as log } from './log.ts';
import { createService } from './service.ts';

/** What wrangler.jsonc gives the Worker: the database, and the settings as texts. */
type Bindings = { HYPERDRIVE: { connectionString: string } } & Record<string, unknown>;

interface Context {
  waitUntil(task: Promise<unknown>): void;
}

/** An entrance of this Worker. `addressHeader` holds the address of the client there. */
const entrance = (addressHeader: string) => ({
  async fetch(request: Request, bindings: Bindings, context: Context): Promise<Response> {
    const running: Promise<void>[] = [];
    let service: Awaited<ReturnType<typeof createService>>;
    try {
      const texts = Object.entries(bindings).filter(
        (entry): entry is [string, string] => typeof entry[1] === 'string',
      );
      const config = readConfig({
        ...Object.fromEntries(texts),
        DATABASE_URL: bindings.HYPERDRIVE.connectionString,
        // Depends on the way in, so no setting may say otherwise.
        CLIENT_IP_HEADER: addressHeader,
      });
      service = await createService({
        config,
        mailer: smtpMailer(config),
        log,
        later: (task) => running.push(task),
      });
    } catch (error) {
      log('error', 'not started', { error: aboutError(error).error });
      return new Response(null, { status: 503 });
    }
    try {
      return await service.fetch(request);
    } finally {
      context.waitUntil(Promise.all(running).then(service.close));
    }
  },
});

/** Where requests from outside arrive. Cloudflare sets this header, whatever a client sent. */
export default entrance('cf-connecting-ip');

/**
 * Where the web app sends its requests, which name the client. Only a binding
 * that asks for `fromWebApp` leads here, and never an address.
 */
export const fromWebApp = entrance('x-client-address');
