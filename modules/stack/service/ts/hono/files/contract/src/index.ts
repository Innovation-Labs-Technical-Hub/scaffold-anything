// What a client may rely on: the shapes the service reads and answers, and the
// calls that use them. It has no code of the service, so that an app can depend
// on it.

export { NewAccount, PASSWORD_LENGTH, Session, SignIn } from './accounts.ts';
export type { Client } from './client.ts';
export { createClient } from './client.ts';
export { Problem, refusals } from './problem.ts';
export { product } from './product.ts';
export { NewProject, Project, ProjectList } from './projects.ts';
export type { Answer, Request, Send } from './request.ts';
export { Refused, requestThrough } from './request.ts';
export { NewTask, Task, TaskChange, TaskList } from './tasks.ts';
