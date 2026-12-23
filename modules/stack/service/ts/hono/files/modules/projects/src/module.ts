import type { Database } from '@repo/database';
import type { Clock } from '@repo/kernel';
import { databaseProjects } from './adapters/database-projects.ts';
import type { Projects } from './application/projects.ts';
import { createProjects } from './application/projects.ts';

export { addProjectRoutes } from './adapters/routes.ts';
export type { Projects };

/** Puts the module together. The service calls this, with what the module needs. */
export const projectsModule = (needs: { database: Database; clock: Clock }): Projects =>
  createProjects({ store: databaseProjects(needs.database), clock: needs.clock });
