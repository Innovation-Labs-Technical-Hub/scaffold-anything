import type { Send } from '@repo/sample-service-contract';

type Fetch = typeof globalThis.fetch;

/**
 * Sends as this app. The service takes a change only from the web app and from
 * apps it knows by this name. The client of Better Auth would name Expo Go
 * instead while the app runs in it.
 */
export const fetchAs =
  (scheme: string, fetch: Fetch): Fetch =>
  (input, init) => {
    const headers = new Headers(init?.headers);
    headers.set('expo-origin', `${scheme}://`);
    // The system keeps no cookie: the session is in the secure store only.
    return fetch(input, { ...init, headers, credentials: 'omit' }).catch(unreachable);
  };

// What the web app answers, too, when it does not reach the service.
const unreachable = () => Response.json({ code: 'api-unreachable' }, { status: 502 });

interface Needs {
  origin: string;
  fetch: Fetch;
  /** The session of whoever is signed in. */
  cookie: () => Promise<string>;
}

/** Sends the calls of the contract. */
export const sendTo =
  ({ origin, fetch, cookie }: Needs): Send =>
  async (path, init) =>
    fetch(`${origin}${path}`, { ...init, headers: { ...init.headers, cookie: await cookie() } });
