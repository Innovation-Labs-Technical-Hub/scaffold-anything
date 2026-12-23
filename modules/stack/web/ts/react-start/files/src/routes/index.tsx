import { createFileRoute, redirect } from '@tanstack/react-router';

// Put what a visitor should see first here. Until then the work is the start.
export const Route = createFileRoute('/')({
  beforeLoad: () => {
    throw redirect({ to: '/projects' });
  },
});
