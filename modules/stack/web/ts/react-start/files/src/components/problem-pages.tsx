import { Button } from '@astryxdesign/core/Button';
import { Center } from '@astryxdesign/core/Center';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import type { ErrorComponentProps } from '@tanstack/react-router';
import { useRouter } from '@tanstack/react-router';
import { explain } from '../lib/explain.ts';

export function ErrorPage({ error }: ErrorComponentProps) {
  const router = useRouter();
  return (
    <Center className="min-h-dvh" padding={4}>
      <main>
        <EmptyState
          headingLevel={1}
          title="This page could not be shown"
          description={explain(error)}
          actions={<Button label="Try again" onClick={() => void router.invalidate()} />}
        />
      </main>
    </Center>
  );
}

export const NotFoundPage = () => (
  <Center className="min-h-dvh" padding={4}>
    <main>
      <EmptyState
        headingLevel={1}
        title="There is nothing here"
        description="The address may be wrong, or what was here is gone."
        actions={<Button label="To the start" href="/" />}
      />
    </main>
  </Center>
);
