import { AppShell } from '@astryxdesign/core/AppShell';
import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { TopNav, TopNavHeading } from '@astryxdesign/core/TopNav';
import { product } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { createFileRoute, Outlet, redirect } from '@tanstack/react-router';
import { Usable } from '../components/usable.tsx';
import { sessionQuery, signOut } from '../features/account/index.ts';
import { AppearanceSwitch } from '../features/appearance/index.ts';
import { explain } from '../lib/explain.ts';

// Every page below this one needs a session. This is for the comfort of the
// user: what they may see is decided by the API, with every request.
export const Route = createFileRoute('/_signed-in')({
  beforeLoad: async ({ context, location }) => {
    const session = await context.queryClient.query(sessionQuery);
    if (!session) throw redirect({ to: '/sign-in', search: { from: location.href } });
    return { user: session.user };
  },
  component: SignedIn,
});

function SignedIn() {
  const navigate = Route.useNavigate();
  const leave = useMutation({
    mutationFn: signOut,
    // Loads the page anew, so that nothing of this user stays in memory for the next one.
    onSuccess: () => navigate({ to: '/sign-in', reloadDocument: true }),
  });
  return (
    <AppShell
      height="auto"
      variant="section"
      contentPadding={4}
      topNav={
        <TopNav
          label="Main"
          heading={<TopNavHeading heading={product.name} headingHref="/projects" />}
          endContent={
            <Usable>
              <AppearanceSwitch />
              <Button
                label="Sign out"
                variant="ghost"
                isLoading={leave.isPending}
                onClick={() => leave.mutate()}
              />
            </Usable>
          }
        />
      }
    >
      <div className="mx-auto w-full max-w-2xl">
        {leave.error && (
          <div className="mb-4">
            <Banner status="error" title="You are still signed in" description={explain(leave.error)} />
          </div>
        )}
        <Outlet />
      </div>
    </AppShell>
  );
}
