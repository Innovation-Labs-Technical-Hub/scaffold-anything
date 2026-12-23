// The sample modules in several workspaces. This file goes when they go.

import { randomUUID } from 'node:crypto';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { startTestService } from './testing.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

test('data stays in the workspace it was made in', async () => {
  const { visit } = await testing.signedIn();
  const first = (await visit('GET', '/api/auth/get-session')).body.session.activeOrganizationId;
  const { id } = (await visit('POST', '/api/projects', { name: 'Garden' })).body;
  const second = { name: 'Second', slug: randomUUID() };
  expect((await visit('POST', '/api/auth/organization/create', second)).status).toBe(200);
  expect((await visit('GET', '/api/projects')).body.items).toEqual([]);
  // The same user and the right id, in the wrong workspace.
  expect((await visit('POST', `/api/projects/${id}/archive`)).status).toBe(404);
  // One name, twice: what is unique is unique in one workspace.
  expect((await visit('POST', '/api/projects', { name: 'Garden' })).status).toBe(201);
  await visit('POST', '/api/auth/organization/set-active', { organizationId: first });
  const { items } = (await visit('GET', '/api/projects')).body;
  expect(items.map((project: { id: string }) => project.id)).toEqual([id]);
});
