import { createTestDatabase } from '@repo/database/testing';
import { afterAll, beforeAll, expect, test } from 'vitest';
import type { Project } from '../domain/project.ts';
import * as tables from '../tables.ts';
import { databaseProjects } from './database-projects.ts';

const project = (values: Partial<Project>): Project => ({
  id: crypto.randomUUID(),
  ownerId: 'ann',
  name: 'Garden',
  createdAt: new Date('2026-01-05T08:00:00Z'),
  archivedAt: null,
  ...values,
});

let testing: Awaited<ReturnType<typeof createTestDatabase>>;
beforeAll(async () => {
  testing = await createTestDatabase({ tables });
});
afterAll(() => testing.drop());

test('a project comes back as it was, and only to its owner', async () => {
  const store = databaseProjects(testing.database);
  const garden = project({});
  await store.add(garden);
  expect(await store.find('ann', garden.id)).toEqual(garden);
  expect(await store.find('bob', garden.id)).toBeUndefined();
  expect(await store.newest('bob', 10)).toEqual([]);
});

test('an owner uses a name once, and another owner may use it too', async () => {
  const store = databaseProjects(testing.database);
  await store.add(project({ name: 'Kitchen' }));
  await expect(store.add(project({ name: 'Kitchen' }))).rejects.toThrow('project-name-taken');
  await store.add(project({ name: 'Kitchen', ownerId: 'bob' }));
});

test('a change reaches one project', async () => {
  const store = databaseProjects(testing.database);
  const [first, second] = [
    project({ name: 'First', ownerId: 'cay' }),
    project({ name: 'Second', ownerId: 'cay', createdAt: new Date('2026-01-06T08:00:00Z') }),
  ];
  await store.add(first);
  await store.add(second);
  const archivedAt = new Date('2026-02-01T08:00:00Z');
  await store.save({ ...first, archivedAt });
  expect(await store.newest('cay', 10)).toEqual([second, { ...first, archivedAt }]);
});
