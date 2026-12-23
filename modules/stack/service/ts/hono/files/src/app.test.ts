import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createTestDatabase } from '@repo/database/testing';
import { afterAll, beforeAll, expect, test } from 'vitest';
import type { Mail } from './identity/mail.ts';
import { createService } from './service.ts';

const WEB = 'http://localhost:3000';
const PASSWORD = 'correct horse battery';

const mailbox: Mail[] = [];
const logged: string[] = [];
let testing: Awaited<ReturnType<typeof createTestDatabase>>;
let service: Awaited<ReturnType<typeof createService>>;

const start = (url: string) =>
  createService({
    config: { DATABASE_URL: url, AUTH_SECRET: randomUUID(), WEB_ORIGIN: WEB, CLIENT_IP_HEADER: undefined },
    mailer: { send: async (mail) => void mailbox.push(mail) },
    log: (...line) => void logged.push(JSON.stringify(line)),
  });

beforeAll(async () => {
  const migrations = fileURLToPath(new URL('../migrations', import.meta.url));
  testing = await createTestDatabase({ migrations });
  service = await start(testing.urls.service);
});
afterAll(async () => {
  await service.close();
  await testing.drop();
});

/** A browser: it keeps cookies and names the page it is on. */
function browser(origin = WEB) {
  const jar = new Map<string, string>();
  const address = `198.51.100.${Math.floor(Math.random() * 250) + 1}`;
  return async (method: string, path: string, body?: unknown) => {
    const headers = new Headers({ origin, cookie: [...jar].map(([k, v]) => `${k}=${v}`).join('; ') });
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
    return { status: response.status, type, body: text && type.includes('json') ? JSON.parse(text) : text };
  };
}

async function mailTo(address: string) {
  const mail = await expect.poll(() => mailbox.findLast(({ to }) => to === address)).toBeDefined();
  void mail;
  const { subject, text } = mailbox.findLast(({ to }) => to === address) as Mail;
  return { subject, link: /https?:\S+/.exec(text)?.[0] ?? '' };
}

/** Somebody who has an account and is signed in. */
async function signedIn() {
  const email = `${randomUUID()}@example.com`;
  const visit = browser();
  await visit('POST', '/api/auth/sign-up/email', { name: 'Ann', email, password: PASSWORD });
  await visit('GET', (await mailTo(email)).link);
  return { email, visit };
}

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
  expect((await visit('GET', '/api/projects')).status).toBe(401);
  expect((await visit('POST', '/api/auth/sign-in/email', account)).status).toBe(403);
  await visit('GET', (await mailTo(email)).link);
  expect((await visit('GET', '/api/projects')).body).toEqual({ items: [], more: false });
  await visit('POST', '/api/auth/sign-out', {});
  expect((await visit('GET', '/api/projects')).status).toBe(401);
  expect((await visit('POST', '/api/auth/sign-in/email', account)).status).toBe(200);
  expect((await visit('GET', '/api/projects')).status).toBe(200);
});

test('nobody learns from the answer that an address has an account', async () => {
  const { email } = await signedIn();
  const visit = browser();
  const again = await visit('POST', '/api/auth/sign-up/email', { name: 'Bob', email, password: PASSWORD });
  expect(again.status).toBe(200);
  await expect.poll(async () => (await mailTo(email)).subject).toBe('You already have an account');
});

test('a new password ends the sessions of the old one', async () => {
  const { email, visit } = await signedIn();
  const other = browser();
  await other('POST', '/api/auth/request-password-reset', { email, redirectTo: '/new-password' });
  await expect.poll(async () => (await mailTo(email)).subject).toBe('Choose a new password');
  const token = /reset-password\/([^?]+)/.exec((await mailTo(email)).link)?.[1];
  const newPassword = 'another long password';
  expect((await other('POST', '/api/auth/reset-password', { token, newPassword })).status).toBe(200);
  expect((await visit('GET', '/api/projects')).status).toBe(401);
  expect((await other('POST', '/api/auth/sign-in/email', { email, password: newPassword })).status).toBe(200);
});

test('without a session there is no data', async () => {
  const visit = browser();
  for (const [method, path] of [
    ['GET', '/api/projects'],
    ['POST', '/api/projects'],
    ['PATCH', `/api/tasks/${randomUUID()}`],
    ['GET', '/api/anything'],
  ] as const) {
    const answer = await visit(method, path);
    expect([path, answer.status, answer.body.code]).toEqual([path, 401, 'sign-in-needed']);
    expect(answer.type).toBe('application/problem+json');
  }
});

test('another website cannot use the session', async () => {
  const { visit } = await signedIn();
  const elsewhere = new Headers({ origin: 'https://evil.example', 'content-type': 'application/json' });
  const forged = new Request(`${WEB}/api/projects`, {
    method: 'POST',
    headers: elsewhere,
    body: JSON.stringify({ name: 'Mine now' }),
  });
  expect((await service.fetch(forged)).status).toBe(403);
  const unnamed = new Request(`${WEB}/api/auth/sign-out`, { method: 'POST' });
  expect((await service.fetch(unnamed)).status).toBe(403);
  expect((await visit('GET', '/api/projects')).body.items).toEqual([]);
});

test('a task goes from the request to the database and back, across both modules', async () => {
  const { visit } = await signedIn();
  const project = (await visit('POST', '/api/projects', { name: 'Garden' })).body;
  const tasks = `/api/projects/${project.id}/tasks`;
  const task = await visit('POST', tasks, { title: 'Water the trees' });
  expect([task.status, task.body.done]).toEqual([201, false]);
  const done = await visit('PATCH', `/api/tasks/${task.body.id}`, { done: true });
  expect((await visit('GET', tasks)).body.items).toEqual([done.body]);
  expect((await visit('POST', `/api/projects/${project.id}/archive`)).status).toBe(200);
  const late = await visit('POST', tasks, { title: 'Too late' });
  expect([late.status, late.body.code]).toEqual([409, 'project-archived']);
});

test('the project of somebody else looks like one that does not exist', async () => {
  const [ann, bob] = [await signedIn(), await signedIn()];
  const { id } = (await ann.visit('POST', '/api/projects', { name: 'Secret' })).body;
  const theirs = await bob.visit('POST', `/api/projects/${id}/archive`);
  const none = await bob.visit('POST', `/api/projects/${randomUUID()}/archive`);
  expect(theirs).toEqual(none);
  expect(theirs.status).toBe(404);
  expect((await bob.visit('GET', '/api/projects')).body.items).toEqual([]);
});

test('a request that is not valid is told which fields are wrong', async () => {
  const { visit } = await signedIn();
  const empty = await visit('POST', '/api/projects', { name: ' ' });
  expect([empty.status, empty.body.code, empty.body.fields[0].path]).toEqual([400, 'not-valid', 'name']);
  const taken = async () => visit('POST', '/api/projects', { name: 'Garden' });
  await taken();
  expect((await taken()).body.code).toBe('project-name-taken');
});

test('the log has no address, password or name of anybody', async () => {
  const { email, visit } = await signedIn();
  await visit('POST', '/api/projects', { name: 'Surprise party' });
  const log = logged.join('\n');
  expect(log).toContain('/api/projects');
  for (const secret of [email, PASSWORD, 'Surprise party']) expect(log).not.toContain(secret);
});

test('the service does not run with the rights of the owner', async () => {
  await expect(start(testing.urls.admin)).rejects.toThrow('Use the role that `bun run migrate` makes');
});
