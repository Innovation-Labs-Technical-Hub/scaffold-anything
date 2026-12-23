import { z } from 'zod';

export const Project = z
  .object({
    id: z.uuid(),
    name: z.string(),
    createdAt: z.iso.datetime(),
    archivedAt: z.iso.datetime().nullable(),
  })
  .meta({ id: 'Project' });
export type Project = z.infer<typeof Project>;

/** The newest ones. `more` says that there are older ones. */
export const ProjectList = z.object({ items: z.array(Project), more: z.boolean() });
export type ProjectList = z.infer<typeof ProjectList>;

export const NewProject = z.object({ name: z.string().trim().min(1).max(100) });
export type NewProject = z.infer<typeof NewProject>;
