import type { Clock } from '@repo/kernel';
import { newId, Refusal } from '@repo/kernel';
import type { ProjectDirectory } from '@repo/sample-service-projects';
import type { Task } from '../domain/task.ts';
import { mark, planTask } from '../domain/task.ts';

/** Where tasks are kept. An owner sees only their own. */
export interface TaskStore {
  newest(ownerId: string, projectId: string, limit: number): Promise<Task[]>;
  find(ownerId: string, id: string): Promise<Task | undefined>;
  add(task: Task): Promise<void>;
  save(task: Task): Promise<void>;
}

export interface Tasks {
  list(ownerId: string, projectId: string): Promise<{ items: Task[]; more: boolean }>;
  plan(ownerId: string, projectId: string, title: string): Promise<Task>;
  mark(ownerId: string, taskId: string, done: boolean): Promise<Task>;
}

const PAGE = 100;

export function createTasks(needs: {
  store: TaskStore;
  /** The other module, seen through its public entry. */
  projects: ProjectDirectory;
  clock: Clock;
}): Tasks {
  const { store, projects, clock } = needs;
  return {
    async list(ownerId, projectId) {
      if (!(await projects.stateOf(ownerId, projectId))) throw new Refusal('not-found', 'project-not-found');
      const found = await store.newest(ownerId, projectId, PAGE + 1);
      return { items: found.slice(0, PAGE), more: found.length > PAGE };
    },
    async plan(ownerId, projectId, title) {
      const state = await projects.stateOf(ownerId, projectId);
      if (!state) throw new Refusal('not-found', 'project-not-found');
      if (state === 'archived') throw new Refusal('conflict', 'project-archived');
      const task = planTask({ id: newId(), ownerId, projectId, title, now: clock() });
      await store.add(task);
      return task;
    },
    async mark(ownerId, taskId, done) {
      const task = await store.find(ownerId, taskId);
      if (!task) throw new Refusal('not-found', 'task-not-found');
      const marked = mark(task, done, clock());
      await store.save(marked);
      return marked;
    },
  };
}
