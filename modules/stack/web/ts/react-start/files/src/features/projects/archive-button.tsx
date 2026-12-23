import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { useMutation } from '@tanstack/react-query';
import { Usable } from '../../components/usable.tsx';
import { explain } from '../../lib/explain.ts';
import { archiveProject } from './projects.ts';

export function ArchiveButton({ projectId }: { projectId: string }) {
  const { mutate, isPending, error } = useMutation(archiveProject(projectId));
  return (
    <Usable>
      <div className="self-start">
        <Button label="Archive the project" isLoading={isPending} onClick={() => mutate()} />
      </div>
      {error && <Banner status="error" title={explain(error)} />}
    </Usable>
  );
}
