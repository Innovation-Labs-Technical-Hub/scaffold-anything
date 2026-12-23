import type { OpenAPIHono } from '@hono/zod-openapi';
import { createRoute, z } from '@hono/zod-openapi';
import { NewProject, Project, ProjectList, refusals } from '@repo/sample-service-contract';
import type { Context, Env } from 'hono';
import type { Projects } from '../application/projects.ts';
import type { Project as DomainProject } from '../domain/project.ts';

const json = <Schema>(description: string, schema: Schema) => ({
  description,
  content: { 'application/json': { schema } },
});

const list = createRoute({
  method: 'get',
  path: '/api/projects',
  responses: { 200: json('Your newest projects', ProjectList) },
});

const read = createRoute({
  method: 'get',
  path: '/api/projects/{id}',
  request: { params: z.object({ id: z.uuid() }) },
  responses: {
    200: json('The project', Project),
    ...refusals({ 404: 'You have no such project' }),
  },
});

const start = createRoute({
  method: 'post',
  path: '/api/projects',
  request: { body: { required: true, content: { 'application/json': { schema: NewProject } } } },
  responses: {
    201: json('The new project', Project),
    ...refusals({ 400: 'The name is not valid', 409: 'You already use this name' }),
  },
});

const archive = createRoute({
  method: 'post',
  path: '/api/projects/{id}/archive',
  request: { params: z.object({ id: z.uuid() }) },
  responses: {
    200: json('The archived project', Project),
    ...refusals({ 404: 'You have no such project', 409: 'It is archived already' }),
  },
});

const view = ({ id, name, createdAt, archivedAt }: DomainProject): Project => ({
  id,
  name,
  createdAt: createdAt.toISOString(),
  archivedAt: archivedAt?.toISOString() ?? null,
});

/** Adds the routes. `open` gives the use cases and the user of one request. */
export function addProjectRoutes<E extends Env>(
  app: OpenAPIHono<E>,
  open: (c: Context<E>) => { projects: Projects; userId: string },
) {
  app.openapi(list, async (c) => {
    const { projects, userId } = open(c);
    const { items, more } = await projects.list(userId);
    return c.json({ items: items.map(view), more }, 200);
  });
  app.openapi(read, async (c) => {
    const { projects, userId } = open(c);
    return c.json(view(await projects.read(userId, c.req.valid('param').id)), 200);
  });
  app.openapi(start, async (c) => {
    const { projects, userId } = open(c);
    return c.json(view(await projects.start(userId, c.req.valid('json').name)), 201);
  });
  app.openapi(archive, async (c) => {
    const { projects, userId } = open(c);
    return c.json(view(await projects.archive(userId, c.req.valid('param').id)), 200);
  });
}
