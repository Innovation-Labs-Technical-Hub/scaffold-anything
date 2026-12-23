import type { NewProject } from '@repo/sample-service-contract';
import { Project, ProjectList } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';
import { request } from '../../lib/request.ts';

const path = (id: string) => `/api/projects/${encodeURIComponent(id)}`;

export const projectsQuery = queryOptions({
  queryKey: ['projects'],
  queryFn: ({ signal }) => request(ProjectList, '/api/projects', { signal }),
});

export const projectQuery = (id: string) =>
  queryOptions({
    queryKey: ['projects', id],
    queryFn: ({ signal }) => request(Project, path(id), { signal }),
  });

export const startProject = mutationOptions({
  mutationFn: (body: NewProject) => request(Project, '/api/projects', { method: 'POST', body }),
  onSuccess: (_project, _body, _before, { client }) => client.invalidateQueries({ queryKey: ['projects'] }),
});

export const archiveProject = (id: string) =>
  mutationOptions({
    mutationFn: () => request(Project, `${path(id)}/archive`, { method: 'POST' }),
    onSuccess: (_project, _none, _before, { client }) => client.invalidateQueries({ queryKey: ['projects'] }),
  });
