import { useQuery } from '@tanstack/react-query';
import { Pressable, View } from 'react-native';
import { StyledText } from '../../../components/styled-text.tsx';
import { Waiting } from '../../../components/waiting.tsx';
import { projectsQuery } from '../application/projects.ts';
import { takesChanges } from '../domain/project.ts';
import { useProjects } from './projects.ts';

export function ProjectList({ onOpen }: { onOpen: (id: string) => void }) {
  const query = useQuery(projectsQuery(useProjects()));
  return (
    <Waiting query={query}>
      {({ items, more }) => (
        <View className="gap-2">
          {items.length === 0 && (
            <StyledText look="hint">No projects yet. Give the first one a name above.</StyledText>
          )}
          {items.map((project) => (
            <Pressable
              key={project.id}
              accessibilityRole="button"
              accessibilityLabel={project.name}
              onPress={() => onOpen(project.id)}
              className="min-h-14 flex-row items-center justify-between gap-3 rounded-xl border border-neutral-200 bg-white px-4 active:opacity-70 dark:border-neutral-800 dark:bg-neutral-900"
            >
              <StyledText className="shrink">{project.name}</StyledText>
              {!takesChanges(project) && <StyledText look="hint">Archived</StyledText>}
            </Pressable>
          ))}
          {more && <StyledText look="hint">These are the newest ones. Older ones are not shown.</StyledText>}
        </View>
      )}
    </Waiting>
  );
}
