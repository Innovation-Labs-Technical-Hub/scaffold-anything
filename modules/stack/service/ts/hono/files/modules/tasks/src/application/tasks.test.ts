import type { ProjectState } from '@repo/sample-service-projects';
import { expect, test } from 'vitest';
import type { Task } from '../domain/task.ts';
import type { TaskStore } from './tasks.ts';
import { createTasks } from './tasks.ts';

function memory(): TaskStore {
  const kept = new Map<string, Task>();
  const of = (ownerId: string) => [...kept.values()].filter((task) => task.ownerId === ownerId);
  return {
    newest: async (ownerId, projectId, limit) =>
      of(ownerId)
        .filter((task) => task.projectId === projectId)
        .reverse()
        .slice(0, limit),
    find: async (ownerId, id) => of(ownerId).find((task) => task.id === id),
    add: async (task) => void kept.set(task.id, task),
    save: async (task) => void kept.set(task.id, task),
  };
}

const clock = () => new Date('2026-01-05T08:00:00Z');
/** The projects module, as far as this one knows it. */
const projects = { stateOf: async (_: string, id: string) => states[id] };
const states: Record<string, ProjectState> = { garden: 'open', attic: 'archived' };

test('a task goes into an open project', async () => {
  const tasks = createTasks({ store: memory(), projects, clock });
  const task = await tasks.plan('ann', 'garden', 'Water the trees');
  expect(await tasks.list('ann', 'garden')).toEqual({ items: [task], more: false });
});

test('the state of the project decides, which the other module knows', async () => {
  const tasks = createTasks({ store: memory(), projects, clock });
  await expect(tasks.plan('ann', 'attic', 'Tidy up')).rejects.toThrow('project-archived');
  await expect(tasks.plan('ann', 'cellar', 'Tidy up')).rejects.toThrow('project-not-found');
  await expect(tasks.list('ann', 'cellar')).rejects.toThrow('project-not-found');
});

test('a task of somebody else does not exist', async () => {
  const tasks = createTasks({ store: memory(), projects, clock });
  const { id } = await tasks.plan('ann', 'garden', 'Water the trees');
  await expect(tasks.mark('bob', id, true)).rejects.toThrow('task-not-found');
});
