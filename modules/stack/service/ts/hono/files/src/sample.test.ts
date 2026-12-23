// The sample modules over HTTP. This file goes when they go.

import { randomUUID } from 'node:crypto';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { startTestService } from './testing.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

const signedIn = () => testing.signedIn();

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

test('a text that the database cannot hold is not valid', async () => {
  const { visit } = await signedIn();
  const refused = await visit('POST', '/api/projects', { name: 'Gar\0den' });
  expect([refused.status, refused.body.code]).toEqual([400, 'not-valid']);
});

test('the log has no name of anything', async () => {
  const { visit } = await signedIn();
  await visit('POST', '/api/projects', { name: 'Surprise party' });
  const log = testing.logged.join('\n');
  expect(log).toContain('/api/projects');
  expect(log).not.toContain('Surprise party');
});
