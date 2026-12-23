import { OpenAPIHono } from '@hono/zod-openapi';
import type { Database } from '@repo/database';
import type { Clock } from '@repo/kernel';
import { product } from '@repo/sample-service-contract';
import type { Projects } from '@repo/sample-service-projects/module';
import { addProjectRoutes, projectsModule } from '@repo/sample-service-projects/module';
import type { Tasks } from '@repo/sample-service-tasks/module';
import { addTaskRoutes, tasksModule } from '@repo/sample-service-tasks/module';

/** The use cases for one request, and who asks. */
export interface Modules {
  userId: string;
  projects: Projects;
  tasks: Tasks;
}

export interface Api {
  Variables: { modules: Modules };
}

/** Who gets what. This file is the only place that knows every module. */
export function openModules(needs: { userId: string; database: Database; clock: Clock }): Modules {
  const { userId, database, clock } = needs;
  const projects = projectsModule({ database, clock });
  const tasks = tasksModule({ database, clock, projects });
  return { userId, projects, tasks };
}

export function createRoutes() {
  const routes = new OpenAPIHono<Api>({
    defaultHook: (result) => {
      if (!result.success) throw result.error;
    },
  });
  addProjectRoutes(routes, (c) => c.get('modules'));
  addTaskRoutes(routes, (c) => c.get('modules'));
  return routes;
}

/** The description of the API, for clients in any language. */
export const describeApi = () =>
  createRoutes().getOpenAPI31Document({
    openapi: '3.1.0',
    info: { title: product.name, version: '1' },
  });
