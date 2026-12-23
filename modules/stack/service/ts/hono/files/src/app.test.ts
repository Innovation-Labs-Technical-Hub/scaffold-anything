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
  expect((await visit('GET', '/api/projects')).status).toBe(401);
  expect((await visit('POST', '/api/auth/sign-in/email', account)).status).toBe(403);
  await visit('GET', (await mailTo(email, 'Confirm your e-mail address')).link);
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
  await mailTo(email, 'You already have an account');
});

test('a new password ends the sessions of the old one', async () => {
  const { email, visit } = await signedIn();
  const other = browser();
  await other('POST', '/api/auth/request-password-reset', { email, redirectTo: '/new-password' });
  const { link } = await mailTo(email, 'Choose a new password');
  const token = /reset-password\/([^?]+)/.exec(link)?.[1];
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
  expect((await testing.service.fetch(forged)).status).toBe(403);
  const unnamed = new Request(`${WEB}/api/auth/sign-out`, { method: 'POST' });
  expect((await testing.service.fetch(unnamed)).status).toBe(403);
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
  const archived = await visit('POST', `/api/projects/${project.id}/archive`);
  expect([archived.status, (await visit('GET', `/api/projects/${project.id}`)).body]).toEqual([
    200,
    archived.body,
  ]);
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
  expect((await bob.visit('GET', `/api/projects/${id}`)).status).toBe(404);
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
  const log = testing.logged.join('\n');
  expect(log).toContain('/api/projects');
  for (const secret of [email, PASSWORD, 'Surprise party']) expect(log).not.toContain(secret);
});

test('the service does not run with the rights of the owner', async () => {
  await expect(testing.start(testing.urls.admin)).rejects.toThrow(
    'Use the role that `bun run migrate` makes',
  );
});
