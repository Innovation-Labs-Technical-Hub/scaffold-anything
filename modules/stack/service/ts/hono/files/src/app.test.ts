import { randomUUID } from 'node:crypto';
import { afterAll, beforeAll, expect, test, vi } from 'vitest';
import type { Visit, Visitor } from './testing.ts';
import { APP, PASSWORD, startTestService, WEB } from './testing.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

const browser = (): Visit => testing.browser();
const signedIn = (): Promise<Visitor> => testing.signedIn();
const get = (path: string, headers: Record<string, string>) =>
  testing.service.fetch(new Request(`${WEB}${path}`, { headers }));
/** The session of somebody, as their browser would send it along. */
async function cookieOf({ email }: Visitor): Promise<string> {
  const answer = await testing.service.fetch(
    new Request(`${WEB}/api/auth/sign-in/email`, {
      method: 'POST',
      headers: { origin: WEB, 'content-type': 'application/json' },
      body: JSON.stringify({ email, password: PASSWORD }),
    }),
  );
  return answer.headers
    .getSetCookie()
    .map((cookie) => cookie.split(';', 1)[0])
    .join('; ');
}
/** Whether the service knows who asks: only then does it tell that there is no such route. */
const isIn = async (visit: Visit) => (await visit('GET', '/api/anything')).status === 404;
const mailTo = (address: string, subject: string) => testing.mailTo(address, subject);

test('the service says that it is up and ready', async () => {
  const visit = browser();
  expect((await visit('GET', '/health')).body).toEqual({ status: 'ok' });
  expect((await visit('GET', '/ready')).body).toEqual({ status: 'ready' });
});

test('an account works after its address is confirmed', async () => {
  const email = `${randomUUID()}@example.com`;
  const visit = browser();
  const account = { name: 'Ann', email, password: PASSWORD };
  expect((await visit('POST', '/api/auth/sign-up/email', account)).status).toBe(200);
  expect(await isIn(visit)).toBe(false);
  expect((await visit('POST', '/api/auth/sign-in/email', account)).status).toBe(403);
  await visit('GET', (await mailTo(email, 'Confirm your e-mail address')).link);
  expect(await isIn(visit)).toBe(true);
  await visit('POST', '/api/auth/sign-out', {});
  expect(await isIn(visit)).toBe(false);
  expect((await visit('POST', '/api/auth/sign-in/email', account)).status).toBe(200);
  expect(await isIn(visit)).toBe(true);
});

test('nobody learns from the answer that an address has an account', async () => {
  const { email } = await signedIn();
  const visit = browser();
  const again = await visit('POST', '/api/auth/sign-up/email', { name: 'Bob', email, password: PASSWORD });
  expect(again.status).toBe(200);
  await mailTo(email, 'You already have an account');
});

/** Asks for a link and gives the token in it. */
async function resetToken(visit: Visit, email: string, before?: string): Promise<string> {
  await visit('POST', '/api/auth/request-password-reset', { email, redirectTo: '/new-password' });
  for (;;) {
    const { link } = await mailTo(email, 'Choose a new password');
    const token = /reset-password\/([^?]+)/.exec(link)?.[1];
    if (token && token !== before) return token;
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
}

test('a new password ends the sessions of the old one, and the other links', async () => {
  const { email, visit } = await signedIn();
  const other = browser();
  const first = await resetToken(other, email);
  const second = await resetToken(browser(), email, first);
  const newPassword = 'another long password';
  const reset = (token: string) => other('POST', '/api/auth/reset-password', { token, newPassword });
  expect((await reset(second)).status).toBe(200);
  expect(await isIn(visit)).toBe(false);
  expect((await reset(first)).status).toBe(400);
  expect((await other('POST', '/api/auth/sign-in/email', { email, password: newPassword })).status).toBe(200);
});

test('a password changed while signed in ends the other sessions, and the links', async () => {
  const { email, visit } = await signedIn();
  const other = browser();
  await other('POST', '/api/auth/sign-in/email', { email, password: PASSWORD });
  expect(await isIn(other)).toBe(true);
  const token = await resetToken(browser(), email);
  const newPassword = 'another long password';
  const change = { currentPassword: PASSWORD, newPassword, revokeOtherSessions: false };
  expect((await visit('POST', '/api/auth/change-password', change)).status).toBe(200);
  expect([await isIn(visit), await isIn(other)]).toEqual([true, false]);
  expect((await other('POST', '/api/auth/reset-password', { token, newPassword })).status).toBe(400);
});

test('the service checks the name of an account, and tells nothing about the address', async () => {
  const { email, visit } = await signedIn();
  for (const name of ['', ' ', 'x'.repeat(101)]) {
    for (const address of [email, `${randomUUID()}@example.com`]) {
      const account = { name, email: address, password: PASSWORD };
      expect((await browser()('POST', '/api/auth/sign-up/email', account)).status).toBe(400);
    }
    expect((await visit('POST', '/api/auth/update-user', { name })).status).toBe(400);
  }
  for (const address of [email, `${randomUUID()}@example.com`]) {
    const account = { name: 'Ann', image: 'a\0b', email: address, password: PASSWORD };
    expect((await browser()('POST', '/api/auth/sign-up/email', account)).status).toBe(400);
  }
  await visit('POST', '/api/auth/update-user', { name: `${' '.repeat(200)}Bob ` });
  expect((await visit('GET', '/api/auth/get-session')).body.user.name).toBe('Bob');
});

test('without a session there is no data', async () => {
  const visit = browser();
  for (const [method, path] of [
    ['GET', '/api/anything'],
    ['POST', '/api/anything'],
    ['PATCH', `/api/anything/${randomUUID()}`],
  ] as const) {
    const answer = await visit(method, path);
    expect([path, answer.status, answer.body.code]).toEqual([path, 401, 'sign-in-needed']);
    expect(answer.type).toBe('application/problem+json');
    expect(answer.cache).toBe('no-store');
  }
});

test('another website cannot use the session', async () => {
  const { visit } = await signedIn();
  const elsewhere = new Headers({ origin: 'https://evil.example', 'content-type': 'application/json' });
  const forged = new Request(`${WEB}/api/auth/sign-out`, {
    method: 'POST',
    headers: elsewhere,
    body: '{}',
  });
  expect((await testing.service.fetch(forged)).status).toBe(403);
  const unnamed = new Request(`${WEB}/api/auth/sign-out`, { method: 'POST' });
  expect((await testing.service.fetch(unnamed)).status).toBe(403);
  expect(await isIn(visit)).toBe(true);
});

test('an app that the service knows is answered like the web app', async () => {
  const { email, visit } = await testing.signedIn(testing.browser({ 'expo-origin': APP }));
  expect(await isIn(visit)).toBe(true);
  expect((await visit('POST', '/api/anything', {})).status).toBe(404);
  await visit('POST', '/api/auth/sign-out', {});
  expect(await isIn(visit)).toBe(false);
  expect((await visit('POST', '/api/auth/sign-in/email', { email, password: PASSWORD })).status).toBe(200);
  expect(await isIn(visit)).toBe(true);
});

test('nobody else gets in by naming an app', async () => {
  const cookie = await cookieOf(await signedIn());
  for (const names of [
    {},
    { 'expo-origin': '' },
    { 'expo-origin': 'other://' },
    { 'expo-origin': `${APP}evil` },
    { 'expo-origin': WEB },
    // A page of another website: the browser says so, whatever the page adds.
    { origin: 'https://evil.example', 'expo-origin': APP },
    { origin: 'null', 'expo-origin': APP },
    { origin: APP },
  ]) {
    for (const path of ['/api/auth/sign-out', '/api/anything']) {
      const init = { method: 'POST', headers: { ...names, cookie }, body: '{}' };
      const answer = await testing.service.fetch(new Request(`${WEB}${path}`, init));
      expect([names, answer.status]).toEqual([names, 403]);
      expect(await answer.json()).toMatchObject({ code: 'origin' });
    }
  }
  expect((await get('/api/anything', { cookie })).status).toBe(404);
});

test('a browser is never told that another website may ask', async () => {
  for (const path of ['/api/auth/sign-in/email', '/api/auth/get-session', '/api/anything']) {
    for (const method of ['OPTIONS', 'GET', 'POST']) {
      const headers = {
        origin: 'https://evil.example',
        'access-control-request-method': 'POST',
        'access-control-request-headers': 'expo-origin,content-type',
      };
      const answer = await testing.service.fetch(new Request(`${WEB}${path}`, { method, headers }));
      const allowed = [...answer.headers.keys()].filter((name) => name.startsWith('access-control-'));
      expect([method, path, allowed]).toEqual([method, path, []]);
    }
  }
});

test('no link in a mail leads into an app', async () => {
  const { email, visit } = await testing.signedIn(testing.browser({ 'expo-origin': APP }));
  const asked = await visit('POST', '/api/auth/request-password-reset', {
    email,
    redirectTo: `${APP}new-password`,
  });
  expect(asked.status).toBe(403);
  const account = { name: 'Bob', email: `${randomUUID()}@example.com`, password: PASSWORD };
  const signUp = { ...account, callbackURL: `${APP}sign-in` };
  expect((await visit('POST', '/api/auth/sign-up/email', signUp)).status).toBe(403);
});

test('nobody who asks here shares a count of attempts with somebody else', async () => {
  // Chance that repeats itself, as it does now and then.
  const chance = vi.spyOn(Math, 'random').mockReturnValue(0.5);
  const attempt = { email: `${randomUUID()}@example.com`, password: PASSWORD };
  const direct = () =>
    new Request(`${WEB}/api/auth/sign-in/email`, {
      method: 'POST',
      headers: { origin: WEB, 'content-type': 'application/json' },
      body: JSON.stringify(attempt),
    });
  const browsers: number[] = [];
  const others: number[] = [];
  // One more than the service takes from one address in a row.
  for (let n = 0; n < 4; n++) {
    browsers.push((await browser()('POST', '/api/auth/sign-in/email', attempt)).status);
    others.push((await testing.service.fetch(direct())).status);
  }
  chance.mockRestore();
  expect({ browsers, others }).toEqual({ browsers: [401, 401, 401, 401], others: [401, 401, 401, 401] });
});

test('the log has no address or password of anybody, and no path', async () => {
  const { email, visit } = await signedIn();
  await visit('GET', '/api/somebody');
  const log = testing.logged.join('\n');
  expect(log).toContain('/api/*');
  for (const secret of [email, PASSWORD, '/api/somebody']) expect(log).not.toContain(secret);
});

test('the service does not run with the rights of the owner', async () => {
  await expect(testing.start(testing.urls.admin)).rejects.toThrow(
    'Use the role that `bun run migrate` makes',
  );
});
