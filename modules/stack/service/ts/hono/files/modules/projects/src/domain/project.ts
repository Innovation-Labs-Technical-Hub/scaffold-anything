import { Refusal } from '@repo/kernel';

export interface Project {
  readonly id: string;
  readonly ownerId: string;
  readonly name: string;
  readonly createdAt: Date;
  readonly archivedAt: Date | null;
}

export const LONGEST_NAME = 100;

export function startProject(from: { id: string; ownerId: string; name: string; now: Date }): Project {
  const name = from.name.trim();
  if (name === '' || name.length > LONGEST_NAME) throw new Refusal('invalid', 'project-name');
  return { id: from.id, ownerId: from.ownerId, name, createdAt: from.now, archivedAt: null };
}

export function archive(project: Project, now: Date): Project {
  if (project.archivedAt) throw new Refusal('conflict', 'project-already-archived');
  return { ...project, archivedAt: now };
}
