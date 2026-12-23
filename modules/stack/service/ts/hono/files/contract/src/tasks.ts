import { z } from 'zod';
import type { Request } from './request.ts';

export const Task = z
  .object({
    id: z.uuid(),
    projectId: z.uuid(),
    title: z.string(),
    done: z.boolean(),
    createdAt: z.iso.datetime(),
  })
  .meta({ id: 'Task' });
export type Task = z.infer<typeof Task>;

/** The newest ones. `more` says that there are older ones. */
export const TaskList = z.object({ items: z.array(Task), more: z.boolean() });
export type TaskList = z.infer<typeof TaskList>;

export const NewTask = z.object({ title: z.string().trim().min(1).max(200) });
export type NewTask = z.infer<typeof NewTask>;

export const TaskChange = z.object({ done: z.boolean() });
export type TaskChange = z.infer<typeof TaskChange>;

const ofProject = (id: string) => `/api/projects/${encodeURIComponent(id)}/tasks`;

export const taskCalls = (request: Request) => ({
  list: (projectId: string, signal?: AbortSignal) => request(TaskList, ofProject(projectId), { signal }),
  plan: (projectId: string, body: NewTask) => request(Task, ofProject(projectId), { method: 'POST', body }),
  mark: (id: string, body: TaskChange) =>
    request(Task, `/api/tasks/${encodeURIComponent(id)}`, { method: 'PATCH', body }),
});
