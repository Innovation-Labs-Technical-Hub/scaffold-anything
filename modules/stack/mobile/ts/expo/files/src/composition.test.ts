import { Refused } from '@repo/sample-service-contract';
import * as SecureStore from 'expo-secure-store';
import { openAuthSessionAsync } from 'expo-web-browser';
import { accounts, projects } from './composition.ts';
import { explain } from './lib/explain.ts';
import { fetchAs } from './platform/send.ts';

// The app as it is put together, with a service and a secure store of the test.

jest.mock('expo-secure-store', () => {
  const kept = new Map<string, string>();
  return {
    WHEN_UNLOCKED_THIS_DEVICE_ONLY: 'only here',
    kept,
    getItem: (key: string) => kept.get(key) ?? null,
    getItemAsync: async (key: string) => kept.get(key) ?? null,
    setItem: (key: string, value: string) => void kept.set(key, value),
    setItemAsync: jest.fn(async (key: string, value: string) => void kept.set(key, value)),
  };
});

jest.mock('expo-web-browser', () => ({ openAuthSessionAsync: jest.fn(async () => ({ type: 'dismiss' })) }));

// In Expo Go, where the client of Better Auth would not name this app.
jest.mock('expo-constants', () => ({
  ...jest.requireActual('expo-constants'),
  __esModule: true,
  default: {
    executionEnvironment: 'storeClient',
    expoConfig: { scheme: 'scaffold-sample', hostUri: '127.0.0.1:8081' },
  },
}));

const { kept } = SecureStore as unknown as { kept: Map<string, string> };
const ORIGIN = 'http://localhost:3000';
const SESSION = 'better-auth.session_token=secret.signature';
const ANN = { id: '1', name: 'Ann', email: 'ann@example.com' };
const signIn = { email: ANN.email, password: 'correct horse battery' };

/** What the service was asked, and what it answers. */
const asked: { url: string; headers: Headers; init: RequestInit }[] = [];
const answers: Record<string, () => Response> = {};

beforeEach(() => {
  kept.clear();
  jest.mocked(SecureStore.setItemAsync).mockClear();
  asked.length = 0;
  const cookie = { 'set-cookie': `${SESSION}; Max-Age=600; Path=/; HttpOnly` };
  Object.assign(answers, {
    '/api/auth/sign-in/email': () => Response.json({ user: ANN }, { headers: cookie }),
    '/api/auth/get-session': () => Response.json({ user: ANN, session: { id: '2' } }),
    '/api/auth/sign-out': () => Response.json({ success: true }),
    '/api/projects': () => Response.json({ items: [], more: false }),
  });
  globalThis.fetch = async (input, init = {}) => {
    const url = String(input);
    asked.push({ url, headers: new Headers(init.headers), init });
    const answer = url.startsWith(ORIGIN) && answers[url.slice(ORIGIN.length)];
    return answer ? answer() : Response.json({ code: 'route-not-found' }, { status: 404 });
  };
});

test('the session goes into the secure store, and along with every request', async () => {
  await accounts.signIn(signIn);
  expect([...kept.values()].join()).toContain('secret.signature');
  for (const [, , options] of jest.mocked(SecureStore.setItemAsync).mock.calls)
    expect(options).toEqual({ keychainAccessible: 'only here' });
  expect(await accounts.current()).toEqual(ANN);
  await projects.list();
  expect(asked.map(({ url, headers }) => [url, headers.get('cookie')]).slice(1)).toEqual([
    [`${ORIGIN}/api/auth/get-session`, SESSION],
    [`${ORIGIN}/api/projects`, SESSION],
  ]);
});

test('every request names this app and nothing else', async () => {
  await accounts.signIn(signIn);
  await accounts.current();
  await projects.list();
  await accounts.signOut();
  expect(asked).toHaveLength(4);
  for (const { headers, init } of asked) {
    const named = [headers.get('expo-origin'), headers.get('origin'), init.credentials];
    expect(named).toEqual(['scaffold-sample://', null, 'omit']);
  }
});

test('nothing but the cookie is kept, and nothing after signing out', async () => {
  await accounts.signIn(signIn);
  await accounts.current();
  expect([...kept.values()].join()).not.toContain(ANN.email);
  // Also when the service cannot be reached.
  answers['/api/auth/sign-out'] = () => Response.json({}, { status: 502 });
  await expect(accounts.signOut()).rejects.toThrow('502');
  expect([...kept.values()].join()).not.toContain('secret');
});

// The service puts its own address of the web app before a path.
test('links in mails lead to the web app', async () => {
  await accounts.signUp({ ...signIn, name: 'Ann' }).catch(() => undefined);
  await accounts.askForNewPassword({ email: ANN.email }).catch(() => undefined);
  await accounts.signIn(signIn);
  const bodies = asked.map(({ init }) => JSON.parse(String(init.body)));
  const links = bodies.map((body) => body.callbackURL ?? body.redirectTo);
  // A sign-in names none: see below. Its link leads to the start of the web app.
  expect(links).toEqual(['/sign-in', '/new-password', undefined]);
});

// The service answers a sign-in that names a page with a redirect to it, and the
// client for Expo opens a browser for that, over the app.
test('signing in opens no browser', async () => {
  const answer = answers['/api/auth/sign-in/email'];
  answers['/api/auth/sign-in/email'] = () => {
    const { callbackURL } = JSON.parse(String(asked.at(-1)?.init.body));
    return callbackURL
      ? Response.json({ user: ANN, redirect: true, url: callbackURL })
      : (answer as () => Response)();
  };
  await accounts.signIn(signIn);
  expect(openAuthSessionAsync).not.toHaveBeenCalled();
});

test('a refusal keeps its code', async () => {
  const code = 'INVALID_EMAIL_OR_PASSWORD';
  answers['/api/auth/sign-in/email'] = () => Response.json({ code, message: 'No' }, { status: 401 });
  await expect(accounts.signIn(signIn)).rejects.toEqual(new Refused(401, code));
});

/**
 * The `Response` of a phone, which has less than the one of Node.js, where this
 * test runs. React Native brings its own only where there is no `fetch`, as on a
 * phone, so it is loaded that way.
 */
function responseOfPhone(): typeof Response {
  const { fetch, Headers, Request, Response } = globalThis;
  Object.assign(globalThis, { fetch: undefined });
  try {
    return jest.requireActual('react-native/Libraries/Network/fetch').Response;
  } finally {
    Object.assign(globalThis, { fetch, Headers, Request, Response });
  }
}

test('a phone without a network says that the service does not answer', async () => {
  const ofNode = globalThis.Response;
  globalThis.Response = responseOfPhone();
  expect(globalThis.Response).not.toHaveProperty('json');
  globalThis.fetch = async () => {
    throw new TypeError('Network request failed');
  };
  try {
    const unreachable = new Refused(502, 'api-unreachable');
    await expect(accounts.signIn(signIn)).rejects.toEqual(unreachable);
    await expect(accounts.current()).rejects.toEqual(unreachable);
    await expect(projects.list()).rejects.toEqual(unreachable);
    expect(explain(unreachable)).toBe('The service does not answer. Try again in a moment.');
    const answer = await fetchAs('scaffold-sample', globalThis.fetch)(ORIGIN);
    expect(answer.headers.get('content-type')).toBe('application/json');
  } finally {
    globalThis.Response = ofNode;
  }
});
