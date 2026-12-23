import { Banner } from '@astryxdesign/core/Banner';
import { Link } from '@astryxdesign/core/Link';
import { createFileRoute } from '@tanstack/react-router';
import { z } from 'zod';
import { AccountPage, NewPasswordForm } from '../features/account/index.ts';

export const Route = createFileRoute('/new-password')({
  // The API adds the token when it leads here from the link in the mail.
  validateSearch: z.object({ token: z.string().optional().catch(undefined) }),
  component: NewPasswordPage,
});

function NewPasswordPage() {
  const { token } = Route.useSearch();
  const navigate = Route.useNavigate();
  return (
    <AccountPage
      title="Choose a new password"
      footer={<Link href="/forgot-password">Ask for a new link</Link>}
    >
      {token ? (
        <NewPasswordForm token={token} onChanged={() => navigate({ to: '/sign-in' })} />
      ) : (
        <Banner status="warning" title="This link does not work any more" />
      )}
    </AccountPage>
  );
}
