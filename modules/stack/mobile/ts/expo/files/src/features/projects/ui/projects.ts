import { place, useGiven } from '../../../lib/given.ts';
import type { Projects } from '../application/projects.ts';

export const ProjectsContext = place<Projects>();
export const useProjects = () => useGiven(ProjectsContext);
