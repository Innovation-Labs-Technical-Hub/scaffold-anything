import type { Client, NewTask } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';
import type { Mark } from '../domain/task.ts';

/** What this feature needs from outside. */
export type Tasks = Client['tasks'];

export const tasksQuery = (tasks: Tasks, projectId: string) =>
  queryOptions({ queryKey: ['tasks', projectId], queryFn: ({ signal }) => tasks.list(projectId, signal) });

export const planTask = (tasks: Tasks, projectId: string) =>
  mutationOptions({
    mutationFn: (body: NewTask) => tasks.plan(projectId, body),
    onSuccess: (_task, _body, _before, { client }) => client.invalidateQueries(tasksQuery(tasks, projectId)),
  });

export const markTask = (tasks: Tasks, projectId: string) =>
  mutationOptions({
    mutationFn: ({ id, done }: Mark) => tasks.mark(id, { done }),
    onSettled: (_task, _error, _mark, _before, { client }) =>
      client.invalidateQueries(tasksQuery(tasks, projectId)),
  });
