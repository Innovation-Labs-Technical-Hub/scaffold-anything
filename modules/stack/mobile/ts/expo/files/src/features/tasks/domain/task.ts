import type { Task } from '@repo/sample-service-contract';

/** A task with a mark the service has not answered yet. */
export interface Mark {
  id: string;
  done: boolean;
}

/** The tasks as they will be once the service has taken the mark. */
export const withMark = (tasks: Task[], mark: Mark | undefined): Task[] =>
  mark ? tasks.map((task) => (task.id === mark.id ? { ...task, done: mark.done } : task)) : tasks;
