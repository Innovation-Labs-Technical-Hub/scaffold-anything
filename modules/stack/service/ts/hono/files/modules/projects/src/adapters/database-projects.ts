import type { Database } from '@repo/database';
import { and, desc, eq, UniqueViolation } from '@repo/database';
import { Refusal } from '@repo/kernel';
import type { ProjectStore } from '../application/projects.ts';
import { projects } from '../tables.ts';

export function databaseProjects(database: Database): ProjectStore {
  const owned = (ownerId: string, id: string) => and(eq(projects.ownerId, ownerId), eq(projects.id, id));
  return {
    newest: (ownerId, limit) =>
      database.list(projects, {
        where: eq(projects.ownerId, ownerId),
        orderBy: [desc(projects.createdAt), desc(projects.id)],
        limit,
      }),
    find: (ownerId, id) => database.find(projects, owned(ownerId, id)),
    async add(project) {
      try {
        await database.insert(projects, project);
      } catch (error) {
        // The database decides: two requests can ask for one name at once.
        if (error instanceof UniqueViolation) throw new Refusal('conflict', 'project-name-taken');
        throw error;
      }
    },
    async save({ id, ownerId, ...changed }) {
      await database.update(projects, changed, owned(ownerId, id));
    },
  };
}
