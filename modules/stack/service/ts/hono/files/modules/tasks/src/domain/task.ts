import { Refusal } from '@repo/kernel';

export interface Task {
  readonly id: string;
  readonly ownerId: string;
  readonly projectId: string;
  readonly title: string;
  readonly createdAt: Date;
  readonly doneAt: Date | null;
}

export const LONGEST_TITLE = 200;

export function planTask(from: {
  id: string;
  ownerId: string;
  projectId: string;
  title: string;
  now: Date;
}): Task {
  const { now, ...named } = from;
  const title = from.title.trim();
  if (title === '' || title.length > LONGEST_TITLE) throw new Refusal('invalid', 'task-title');
  return { ...named, title, createdAt: now, doneAt: null };
}

/** Marking a task as done twice keeps the first moment. */
export function mark(task: Task, done: boolean, now: Date): Task {
  return { ...task, doneAt: done ? (task.doneAt ?? now) : null };
}
