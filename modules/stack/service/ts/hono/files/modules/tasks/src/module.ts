import type { Database } from '@repo/database';
import type { Clock } from '@repo/kernel';
import type { ProjectDirectory } from '@repo/sample-service-projects';
import { databaseTasks } from './adapters/database-tasks.ts';
import type { Tasks } from './application/tasks.ts';
import { createTasks } from './application/tasks.ts';

export { addTaskRoutes } from './adapters/routes.ts';
export type { Tasks };

/** Puts the module together. The service calls this, with what the module needs. */
export const tasksModule = (needs: { database: Database; projects: ProjectDirectory; clock: Clock }): Tasks =>
  createTasks({ store: databaseTasks(needs.database), projects: needs.projects, clock: needs.clock });
