// For tests: the whole service on a database of its own, and browsers for it.

import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import type { TestDatabase } from '@repo/database/testing';
import { createTestDatabase } from '@repo/database/testing';
import type { Mail } from './identity/mail.ts';
import { createService } from './service.ts';

export const WEB = 'http://localhost:3000';
/** The app outside the browser that the service knows. */
export const APP = 'scaffold-sample://';
export const PASSWORD = 'correct horse battery';

export interface Answer {
  status: number;
  type: string;
  /** What a cache may do with it. */
  cache: string | null;
  // biome-ignore lint/suspicious/noExplicitAny: a test reads what it expects, and fails when it is not there
  body: any;
}

/** Sends a request the way a page of the web app does. */
export type Visit = (method: string, path: string, body?: unknown) => Promise<Answer>;

/** Somebody who has an account and is signed in. */
export interface Visitor {
  email: string;
  visit: Visit;
}

export async function startTestService() {
  const mailbox: Mail[] = [];
  const logged: string[] = [];
  const start = (url: string) =>
    createService({
      config: {
        DATABASE_URL: url,
        AUTH_SECRET: randomUUID(),
        WEB_ORIGIN: WEB,
        APP_ORIGINS: [APP],
        CLIENT_IP_HEADER: undefined,
      },
      mailer: { send: async (mail) => void mailbox.push(mail) },
      log: (...line) => void logged.push(JSON.stringify(line)),
    });
  const migrations = fileURLToPath(new URL('../migrations', import.meta.url));
  const testing: TestDatabase = await createTestDatabase({ migrations });
  const service = await start(testing.urls.service);

  // The service counts attempts by address. Whoever asks here gets one that
  // nobody had before, so that no test uses up the attempts of another.
  let addresses = 0;
  const newAddress = () => {
    addresses += 1;
    return `198.18.${Math.floor(addresses / 256)}.${addresses % 256}`;
  };

  /**
   * A browser: it keeps cookies and names the page it is on. An app does the
   * same with other `names`.
   */
  function browser(names: Record<string, string> = { origin: WEB }): Visit {
    const jar = new Map<string, string>();
    const address = newAddress();
    return async (method, path, body) => {
      const headers = new Headers({
        ...names,
        cookie: [...jar].map(([name, value]) => `${name}=${value}`).join('; '),
      });
      if (body !== undefined) headers.set('content-type', 'application/json');
      const response = await service.fetch(
        new Request(new URL(path, WEB), {
          method,
          headers,
          body: body === undefined ? null : JSON.stringify(body),
        }),
        address,
      );
      for (const cookie of response.headers.getSetCookie()) {
        const [, name = '', value = ''] = /^([^=]+)=([^;]*)/.exec(cookie) ?? [];
        if (value) jar.set(name, value);
        else jar.delete(name);
      }
      const text = await response.text();
      const type = response.headers.get('content-type') ?? '';
      const cache = response.headers.get('cache-control');
      return {
        status: response.status,
        type,
        cache,
        body: text && type.includes('json') ? JSON.parse(text) : text,
      };
    };
  }

  /** Waits for a mail to an address. The newest one counts. */
  async function mailTo(address: string, subject: string) {
    for (let tries = 0; tries < 200; tries++) {
      const mail = mailbox.findLast((sent) => sent.to === address && sent.subject === subject);
      if (mail) return { link: /https?:\S+/.exec(mail.text)?.[0] ?? '' };
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    throw new Error(`no mail "${subject}" came`);
  }

  async function signedIn(visit = browser()): Promise<Visitor> {
    const email = `${randomUUID()}@example.com`;
    await visit('POST', '/api/auth/sign-up/email', { name: 'Ann', email, password: PASSWORD });
    await visit('GET', (await mailTo(email, 'Confirm your e-mail address')).link);
    return { email, visit };
  }

  return {
    service: {
      ...service,
      /** A request that no browser made comes from an address of its own too. */
      fetch: (request: Request, address = newAddress()) => service.fetch(request, address),
    },
    /** Starts another one with the role in `url`. */
    start,
    urls: testing.urls,
    logged,
    browser,
    mailTo,
    signedIn,
    async stop() {
      await service.close();
      await testing.drop();
    },
  };
}
