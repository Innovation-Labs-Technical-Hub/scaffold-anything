import { expect, test } from 'vitest';
import type { Project } from '../domain/project.ts';
import type { ProjectStore } from './projects.ts';
import { createProjects } from './projects.ts';

/** A store in memory: the use cases do not notice the difference. */
function memory(): ProjectStore {
  const kept = new Map<string, Project>();
  const of = (ownerId: string) => [...kept.values()].filter((project) => project.ownerId === ownerId);
  return {
    newest: async (ownerId, limit) => of(ownerId).reverse().slice(0, limit),
    find: async (ownerId, id) => of(ownerId).find((project) => project.id === id),
    add: async (project) => void kept.set(project.id, project),
    save: async (project) => void kept.set(project.id, project),
  };
}

const clock = () => new Date('2026-01-05T08:00:00Z');

test('an archived project says so to other modules', async () => {
  const projects = createProjects({ store: memory(), clock });
  const { id } = await projects.start('ann', 'Garden');
  expect(await projects.stateOf('ann', id)).toBe('open');
  await projects.archive('ann', id);
  expect(await projects.stateOf('ann', id)).toBe('archived');
});

test('a project of somebody else does not exist', async () => {
  const projects = createProjects({ store: memory(), clock });
  const { id } = await projects.start('ann', 'Garden');
  expect((await projects.read('ann', id)).name).toBe('Garden');
  await expect(projects.read('bob', id)).rejects.toThrow('project-not-found');
  expect(await projects.stateOf('bob', id)).toBeUndefined();
  await expect(projects.archive('bob', id)).rejects.toThrow('project-not-found');
});

test('a long list ends after a page and says that there is more', async () => {
  const projects = createProjects({ store: memory(), clock });
  for (let n = 0; n < 101; n += 1) await projects.start('ann', `Project ${n}`);
  const { items, more } = await projects.list('ann');
  expect([items.length, items[0]?.name, more]).toEqual([100, 'Project 100', true]);
});
