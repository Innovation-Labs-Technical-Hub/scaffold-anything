import { z } from 'zod';
import type { Request } from './request.ts';

export const Project = z
  .object({
    id: z.uuid(),
    name: z.string(),
    createdAt: z.iso.datetime(),
    archivedAt: z.iso.datetime().nullable(),
  })
  .meta({ id: 'Project' });
export type Project = z.infer<typeof Project>;

/** The newest ones. `more` says that there are older ones. */
export const ProjectList = z.object({ items: z.array(Project), more: z.boolean() });
export type ProjectList = z.infer<typeof ProjectList>;

export const NewProject = z.object({ name: z.string().trim().min(1).max(100) });
export type NewProject = z.infer<typeof NewProject>;

const one = (id: string) => `/api/projects/${encodeURIComponent(id)}`;

export const projectCalls = (request: Request) => ({
  list: (signal?: AbortSignal) => request(ProjectList, '/api/projects', { signal }),
  read: (id: string, signal?: AbortSignal) => request(Project, one(id), { signal }),
  start: (body: NewProject) => request(Project, '/api/projects', { method: 'POST', body }),
  archive: (id: string) => request(Project, `${one(id)}/archive`, { method: 'POST' }),
});
