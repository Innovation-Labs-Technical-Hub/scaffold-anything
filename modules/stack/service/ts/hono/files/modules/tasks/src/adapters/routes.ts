import type { OpenAPIHono } from '@hono/zod-openapi';
import { createRoute, z } from '@hono/zod-openapi';
import { NewTask, refusals, Task, TaskChange, TaskList } from '@repo/sample-service-contract';
import type { Context, Env } from 'hono';
import type { Tasks } from '../application/tasks.ts';
import type { Task as DomainTask } from '../domain/task.ts';

const json = <Schema>(description: string, schema: Schema) => ({
  description,
  content: { 'application/json': { schema } },
});
const params = z.object({ id: z.uuid() });

const list = createRoute({
  method: 'get',
  path: '/api/projects/{id}/tasks',
  request: { params },
  responses: {
    200: json('The newest tasks of the project', TaskList),
    ...refusals({ 404: 'You have no such project' }),
  },
});

const plan = createRoute({
  method: 'post',
  path: '/api/projects/{id}/tasks',
  request: { params, body: { required: true, content: { 'application/json': { schema: NewTask } } } },
  responses: {
    201: json('The new task', Task),
    ...refusals({
      400: 'The title is not valid',
      404: 'You have no such project',
      409: 'The project is archived',
    }),
  },
});

const mark = createRoute({
  method: 'patch',
  path: '/api/tasks/{id}',
  request: { params, body: { required: true, content: { 'application/json': { schema: TaskChange } } } },
  responses: {
    200: json('The changed task', Task),
    ...refusals({ 400: 'The change is not valid', 404: 'You have no such task' }),
  },
});

const view = ({ id, projectId, title, createdAt, doneAt }: DomainTask): Task => ({
  id,
  projectId,
  title,
  done: doneAt !== null,
  createdAt: createdAt.toISOString(),
});

/** Adds the routes. `open` gives the use cases and the user of one request. */
export function addTaskRoutes<E extends Env>(
  app: OpenAPIHono<E>,
  open: (c: Context<E>) => { tasks: Tasks; userId: string },
) {
  app.openapi(list, async (c) => {
    const { tasks, userId } = open(c);
    const { items, more } = await tasks.list(userId, c.req.valid('param').id);
    return c.json({ items: items.map(view), more }, 200);
  });
  app.openapi(plan, async (c) => {
    const { tasks, userId } = open(c);
    return c.json(view(await tasks.plan(userId, c.req.valid('param').id, c.req.valid('json').title)), 201);
  });
  app.openapi(mark, async (c) => {
    const { tasks, userId } = open(c);
    return c.json(view(await tasks.mark(userId, c.req.valid('param').id, c.req.valid('json').done)), 200);
  });
}
