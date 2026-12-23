import type { NewTask } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';
import { tasks } from '../../lib/request.ts';

export const tasksQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['tasks', projectId],
    queryFn: ({ signal }) => tasks.list(projectId, signal),
  });

export const planTask = (projectId: string) =>
  mutationOptions({
    mutationFn: (body: NewTask) => tasks.plan(projectId, body),
    onSuccess: (_task, _body, _before, { client }) => client.invalidateQueries(tasksQuery(projectId)),
  });

export const markTask = (projectId: string) =>
  mutationOptions({
    mutationFn: ({ id, done }: { id: string; done: boolean }) => tasks.mark(id, { done }),
    onSettled: (_task, _error, _change, _before, { client }) =>
      client.invalidateQueries(tasksQuery(projectId)),
  });
