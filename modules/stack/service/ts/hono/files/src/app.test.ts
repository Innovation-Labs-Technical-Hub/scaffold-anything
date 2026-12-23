import { randomUUID } from 'node:crypto';
import { afterAll, beforeAll, expect, test } from 'vitest';
import type { Visit, Visitor } from './testing.ts';
import { PASSWORD, startTestService, WEB } from './testing.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

const browser = (): Visit => testing.browser();
const signedIn = (): Promise<Visitor> => testing.signedIn();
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
