import { Banner } from '@astryxdesign/core/Banner';
import { Heading } from '@astryxdesign/core/Heading';
import { Link } from '@astryxdesign/core/Link';
import { VStack } from '@astryxdesign/core/VStack';
import { Refused } from '@repo/sample-service-contract';
import { useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute, notFound } from '@tanstack/react-router';
import { ArchiveButton, projectQuery } from '../../features/projects/index.ts';
import { NewTaskForm, ProjectTasks, tasksQuery } from '../../features/tasks/index.ts';

export const Route = createFileRoute('/_signed-in/projects/$id')({
  async loader({ context: { queryClient }, params: { id } }) {
    try {
      await Promise.all([queryClient.query(projectQuery(id)), queryClient.query(tasksQuery(id))]);
    } catch (error) {
      // An address that holds no id at all is refused as not valid.
      if (error instanceof Refused && (error.status === 404 || error.status === 400)) throw notFound();
      throw error;
    }
  },
  component: ProjectPage,
});

function ProjectPage() {
  const { id } = Route.useParams();
  const { data: project } = useSuspenseQuery(projectQuery(id));
  return (
    <VStack gap={6}>
      <VStack gap={1}>
        <Link href="/projects">All projects</Link>
        <Heading level={1}>{project.name}</Heading>
      </VStack>
      {project.archivedAt ? (
        <Banner status="info" title="This project is archived. It takes no new tasks." />
      ) : (
        <NewTaskForm projectId={id} />
      )}
      <ProjectTasks projectId={id} />
      {!project.archivedAt && <ArchiveButton projectId={id} />}
    </VStack>
  );
}
