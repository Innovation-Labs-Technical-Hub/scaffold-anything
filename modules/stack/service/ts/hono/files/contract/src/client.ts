import { projectCalls } from './projects.ts';
import type { Request } from './request.ts';
import { taskCalls } from './tasks.ts';

/** Every call of the service, for an app that says how a request is sent. */
export const createClient = (request: Request) => ({
  projects: projectCalls(request),
  tasks: taskCalls(request),
});
export type Client = ReturnType<typeof createClient>;
