import type { NewProject } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';
import { projects } from '../../lib/request.ts';

export const projectsQuery = queryOptions({
  queryKey: ['projects'],
  queryFn: ({ signal }) => projects.list(signal),
});

export const projectQuery = (id: string) =>
  queryOptions({
    queryKey: ['projects', id],
    queryFn: ({ signal }) => projects.read(id, signal),
  });

export const startProject = mutationOptions({
  mutationFn: (body: NewProject) => projects.start(body),
  onSuccess: (_project, _body, _before, { client }) => client.invalidateQueries({ queryKey: ['projects'] }),
});

export const archiveProject = (id: string) =>
  mutationOptions({
    mutationFn: () => projects.archive(id),
    onSuccess: (_project, _none, _before, { client }) => client.invalidateQueries({ queryKey: ['projects'] }),
  });
