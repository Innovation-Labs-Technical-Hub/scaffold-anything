import { useRouter } from 'expo-router';
import { Screen } from '../components/screen.tsx';
import { NewProjectForm, ProjectList } from '../features/projects/index.ts';

export default function ProjectsScreen() {
  const router = useRouter();
  return (
    <Screen>
      <NewProjectForm />
      <ProjectList onOpen={(id) => router.push({ pathname: '/projects/[id]', params: { id } })} />
    </Screen>
  );
}
