import { useMutation, useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { Button } from '../../../components/button.tsx';
import { Notice } from '../../../components/notice.tsx';
import { StyledText } from '../../../components/styled-text.tsx';
import { Waiting } from '../../../components/waiting.tsx';
import { explain } from '../../../lib/explain.ts';
import { archiveProject, projectQuery } from '../application/projects.ts';
import { takesChanges } from '../domain/project.ts';
import { useProjects } from './projects.ts';

interface ProjectFrameProps {
  id: string;
  /** What is shown inside the project. It learns whether the project takes changes. */
  children: (canChange: boolean) => ReactNode;
}

export function ProjectFrame({ id, children }: ProjectFrameProps) {
  const projects = useProjects();
  const query = useQuery(projectQuery(projects, id));
  const { mutate, isPending, error } = useMutation(archiveProject(projects, id));
  return (
    <Waiting query={query}>
      {(project) => {
        const canChange = takesChanges(project);
        return (
          <>
            <StyledText look="heading">{project.name}</StyledText>
            {!canChange && (
              <StyledText look="hint">This project is archived. It takes no new tasks.</StyledText>
            )}
            {children(canChange)}
            {error && <Notice title={explain(error)} />}
            {canChange && (
              <Button label="Archive the project" look="plain" isBusy={isPending} onPress={() => mutate()} />
            )}
          </>
        );
      }}
    </Waiting>
  );
}
