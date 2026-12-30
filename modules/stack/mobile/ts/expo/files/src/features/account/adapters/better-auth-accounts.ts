import type { ExpoClientStorage } from '@better-auth/expo/client';
import { expoClient } from '@better-auth/expo/client';
import { Refused, Session } from '@repo/sample-service-contract';
import type { BetterAuthClientPlugin } from 'better-auth/client';
import { createAuthClient } from 'better-auth/client';
import type { Accounts } from '../application/accounts.ts';

interface Needs {
  /** Where the web app is, which passes `/api/` on to the service. */
  origin: string;
  /** The scheme of this app. */
  scheme: string;
  /** Where the session is kept. */
  storage: ExpoClientStorage;
  fetch: typeof globalThis.fetch;
}

/** The accounts of the service, and the cookie that goes along with every other request. */
export function betterAuthAccounts({ origin, scheme, storage, fetch }: Needs) {
  const client = createAuthClient({
    baseURL: origin,
    plugins: [
      // Its copy of the user would be a second truth next to the queries.
      expoClient({ scheme, storagePrefix: scheme, storage, disableCache: true }),
      linksOpenTheWebApp,
    ],
    fetchOptions: { customFetchImpl: fetch },
  });
  const accounts: Accounts = {
    async current() {
      const session = await answered(client.getSession());
      return Session.nullable().parse(session)?.user ?? null;
    },
    signIn: async (body) => void (await answered(client.signIn.email(body))),
    signUp: async (body) => void (await answered(client.signUp.email(body))),
    signOut: async () => void (await answered(client.signOut())),
    askForNewPassword: async (body) =>
      void (await answered(client.requestPasswordReset({ ...body, redirectTo: '/new-password' }))),
  };
  return { accounts, cookie: () => client.getCookie() };
}

/**
 * A link in a mail leads to a page of the web app, never into this app, where
 * another one could take it. The service knows the address of the web app; this
 * phone may reach it under another one. The client for Expo would make a link
 * into this app of such a path, so it is set after that client is done.
 *
 * A sign-in names no page: the service would answer with a redirect to it, and
 * the client for Expo opens a browser over the app for that. The link that a
 * sign-in can send, to confirm the address, leads to the start of the web app.
 */
const linksOpenTheWebApp = {
  id: 'links-open-the-web-app',
  fetchPlugins: [
    {
      id: 'links-open-the-web-app',
      name: 'Links open the web app',
      async init(url, options = {}) {
        if (/\/sign-up\/email$/.test(url)) options.body = { ...options.body, callbackURL: '/sign-in' };
        return { url, options };
      },
    },
  ],
} satisfies BetterAuthClientPlugin;

interface Result {
  data: unknown;
  error: { status: number; code?: string | undefined } | null;
}

async function answered(asked: Promise<Result>): Promise<unknown> {
  const { data, error } = await asked;
  if (error) throw new Refused(error.status, error.code ?? 'unknown');
  return data;
}
