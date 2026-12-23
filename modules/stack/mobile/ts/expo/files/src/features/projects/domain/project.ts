import type { Project } from '@repo/sample-service-contract';

/** An archived project is kept to be read. The service refuses any change of it. */
export const takesChanges = (project: Project) => project.archivedAt === null;
