import { useLocalSearchParams } from 'expo-router';
import { Screen } from '../../components/screen.tsx';
import { ProjectFrame } from '../../features/projects/index.ts';
import { NewTaskForm, TaskList } from '../../features/tasks/index.ts';

export default function ProjectScreen() {
  const { id } = useLocalSearchParams<{ id: string }>();
  return (
    <Screen>
      <ProjectFrame id={id}>
        {(canChange) => (
          <>
            {canChange && <NewTaskForm projectId={id} />}
            <TaskList projectId={id} />
          </>
        )}
      </ProjectFrame>
    </Screen>
  );
}
