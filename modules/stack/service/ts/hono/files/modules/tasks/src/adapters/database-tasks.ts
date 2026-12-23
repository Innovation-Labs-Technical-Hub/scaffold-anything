import type { Database } from '@repo/database';
import { and, desc, eq } from '@repo/database';
import type { TaskStore } from '../application/tasks.ts';
import { tasks } from '../tables.ts';

export function databaseTasks(database: Database): TaskStore {
  const owned = (ownerId: string, id: string) => and(eq(tasks.ownerId, ownerId), eq(tasks.id, id));
  return {
    newest: (ownerId, projectId, limit) =>
      database.list(tasks, {
        where: and(eq(tasks.ownerId, ownerId), eq(tasks.projectId, projectId)),
        orderBy: [desc(tasks.createdAt), desc(tasks.id)],
        limit,
      }),
    find: (ownerId, id) => database.find(tasks, owned(ownerId, id)),
    async add(task) {
      await database.insert(tasks, task);
    },
    async save({ id, ownerId, ...changed }) {
      await database.update(tasks, changed, owned(ownerId, id));
    },
  };
}
