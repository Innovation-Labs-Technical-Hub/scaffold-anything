import { Heading } from '@astryxdesign/core/Heading';
import { VStack } from '@astryxdesign/core/VStack';
import { useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { NewProjectForm, ProjectList, projectsQuery } from '../../features/projects/index.ts';

export const Route = createFileRoute('/_signed-in/projects/')({
  loader: async ({ context }) => {
    await context.queryClient.query(projectsQuery);
  },
  component: ProjectsPage,
});

function ProjectsPage() {
  const { data } = useSuspenseQuery(projectsQuery);
  return (
    <VStack gap={6}>
      <Heading level={1}>Your projects</Heading>
      <NewProjectForm />
      <ProjectList projects={data} />
    </VStack>
  );
}
