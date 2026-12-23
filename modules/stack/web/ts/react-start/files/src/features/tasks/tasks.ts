import type { NewTask } from '@repo/sample-service-contract';
import { Task, TaskList } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';
import { request } from '../../lib/request.ts';

const path = (projectId: string) => `/api/projects/${encodeURIComponent(projectId)}/tasks`;

export const tasksQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['tasks', projectId],
    queryFn: ({ signal }) => request(TaskList, path(projectId), { signal }),
  });

export const planTask = (projectId: string) =>
  mutationOptions({
    mutationFn: (body: NewTask) => request(Task, path(projectId), { method: 'POST', body }),
    onSuccess: (_task, _body, _before, { client }) => client.invalidateQueries(tasksQuery(projectId)),
  });

export const markTask = (projectId: string) =>
  mutationOptions({
    mutationFn: ({ id, done }: { id: string; done: boolean }) =>
      request(Task, `/api/tasks/${encodeURIComponent(id)}`, { method: 'PATCH', body: { done } }),
    onSettled: (_task, _error, _change, _before, { client }) =>
      client.invalidateQueries(tasksQuery(projectId)),
  });
