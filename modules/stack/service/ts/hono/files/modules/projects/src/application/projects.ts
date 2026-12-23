import type { Clock } from '@repo/kernel';
import { newId, Refusal } from '@repo/kernel';
import type { Project } from '../domain/project.ts';
import { archive, startProject } from '../domain/project.ts';

/** Where projects are kept. An owner sees only their own. */
export interface ProjectStore {
  newest(ownerId: string, limit: number): Promise<Project[]>;
  find(ownerId: string, id: string): Promise<Project | undefined>;
  /** Refuses a name the owner already uses. */
  add(project: Project): Promise<void>;
  save(project: Project): Promise<void>;
}

export type ProjectState = 'open' | 'archived';

/** What other modules ask this one. */
export interface ProjectDirectory {
  /** Nothing, when the owner has no such project. */
  stateOf(ownerId: string, projectId: string): Promise<ProjectState | undefined>;
}

export interface Projects extends ProjectDirectory {
  list(ownerId: string): Promise<{ items: Project[]; more: boolean }>;
  read(ownerId: string, projectId: string): Promise<Project>;
  start(ownerId: string, name: string): Promise<Project>;
  archive(ownerId: string, projectId: string): Promise<Project>;
}

const PAGE = 100;

export function createProjects({ store, clock }: { store: ProjectStore; clock: Clock }): Projects {
  async function read(ownerId: string, projectId: string) {
    const project = await store.find(ownerId, projectId);
    if (!project) throw new Refusal('not-found', 'project-not-found');
    return project;
  }
  return {
    read,
    async list(ownerId) {
      const found = await store.newest(ownerId, PAGE + 1);
      return { items: found.slice(0, PAGE), more: found.length > PAGE };
    },
    async start(ownerId, name) {
      const project = startProject({ id: newId(), ownerId, name, now: clock() });
      await store.add(project);
      return project;
    },
    async archive(ownerId, projectId) {
      const archived = archive(await read(ownerId, projectId), clock());
      await store.save(archived);
      return archived;
    },
    async stateOf(ownerId, projectId) {
      const project = await store.find(ownerId, projectId);
      return project && (project.archivedAt ? 'archived' : 'open');
    },
  };
}
