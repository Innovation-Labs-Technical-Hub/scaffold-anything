import { createFileRoute, redirect } from '@tanstack/react-router';
import { z } from 'zod';

// Put what a visitor should see first here. Until then the work is the start.
export const Route = createFileRoute('/')({
  // The link of a mail can lead here. When it does not work any more, the
  // service says why in the address, and the sign-in shows that.
  validateSearch: z.object({ error: z.string().optional().catch(undefined) }),
  beforeLoad: ({ search }) => {
    if (search.error) throw redirect({ to: '/sign-in', search: { error: search.error } });
    throw redirect({ to: '/projects' });
  },
});
