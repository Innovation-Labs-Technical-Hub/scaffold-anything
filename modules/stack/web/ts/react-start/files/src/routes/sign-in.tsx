import { Banner } from '@astryxdesign/core/Banner';
import { HStack } from '@astryxdesign/core/HStack';
import { Link } from '@astryxdesign/core/Link';
import { createFileRoute, redirect } from '@tanstack/react-router';
import { z } from 'zod';
import { AccountPage, SignInForm, sessionQuery } from '../features/account/index.ts';
import { OwnPage } from '../lib/own-page.ts';

const Search = z.object({
  /** Where the user wanted to go. */
  from: OwnPage.optional().catch(undefined),
  /** Set by the API when the link of a mail does not work any more. */
  error: z.string().optional().catch(undefined),
});

export const Route = createFileRoute('/sign-in')({
  validateSearch: Search,
  beforeLoad: async ({ context, search }) => {
    if (await context.queryClient.query(sessionQuery)) throw redirect({ href: search.from ?? '/projects' });
  },
  component: SignInPage,
});

function SignInPage() {
  const { from, error } = Route.useSearch();
  const { queryClient } = Route.useRouteContext();
  const navigate = Route.useNavigate();
  return (
    <AccountPage
      title="Sign in"
      footer={
        <HStack gap={4} wrap="wrap">
          <Link href="/sign-up">Create an account</Link>
          <Link href="/forgot-password">Forgot your password?</Link>
        </HStack>
      }
    >
      {error && (
        <Banner
          status="warning"
          title="This link does not work any more"
          description="Sign in, and we send you a new one."
        />
      )}
      <SignInForm
        onSignedIn={async () => {
          queryClient.clear();
          await navigate({ href: from ?? '/projects' });
        }}
      />
    </AccountPage>
  );
}
