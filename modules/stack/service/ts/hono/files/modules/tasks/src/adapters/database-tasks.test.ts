import { createTestDatabase } from '@repo/database/testing';
import { afterAll, beforeAll, expect, test } from 'vitest';
import type { Task } from '../domain/task.ts';
import * as tables from '../tables.ts';
import { databaseTasks } from './database-tasks.ts';

let testing: Awaited<ReturnType<typeof createTestDatabase>>;
beforeAll(async () => {
  testing = await createTestDatabase({ tables });
});
afterAll(() => testing.drop());

test('a task comes back as it was, only to its owner and in its project', async () => {
  const store = databaseTasks(testing.database);
  const task: Task = {
    id: crypto.randomUUID(),
    ownerId: 'ann',
    projectId: crypto.randomUUID(),
    title: 'Water the trees',
    createdAt: new Date('2026-01-05T08:00:00Z'),
    doneAt: null,
  };
  await store.add(task);
  expect(await store.find('ann', task.id)).toEqual(task);
  expect(await store.find('bob', task.id)).toBeUndefined();
  expect(await store.newest('ann', crypto.randomUUID(), 10)).toEqual([]);
  const done = { ...task, doneAt: new Date('2026-01-06T08:00:00Z') };
  await store.save(done);
  expect(await store.newest('ann', task.projectId, 10)).toEqual([done]);
});
