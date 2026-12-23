import type { Client, NewProject } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';

/** What this feature needs from outside. */
export type Projects = Client['projects'];

const PROJECTS = ['projects'];

export const projectsQuery = (projects: Projects) =>
  queryOptions({ queryKey: PROJECTS, queryFn: ({ signal }) => projects.list(signal) });

export const projectQuery = (projects: Projects, id: string) =>
  queryOptions({ queryKey: [...PROJECTS, id], queryFn: ({ signal }) => projects.read(id, signal) });

export const startProject = (projects: Projects) =>
  mutationOptions({
    mutationFn: (body: NewProject) => projects.start(body),
    onSuccess: (_project, _body, _before, { client }) => client.invalidateQueries({ queryKey: PROJECTS }),
  });

export const archiveProject = (projects: Projects, id: string) =>
  mutationOptions({
    mutationFn: () => projects.archive(id),
    onSuccess: (_project, _none, _before, { client }) => client.invalidateQueries({ queryKey: PROJECTS }),
  });
