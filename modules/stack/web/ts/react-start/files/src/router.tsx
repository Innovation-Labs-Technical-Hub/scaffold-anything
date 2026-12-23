import { Refused } from '@repo/sample-service-contract';
import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query';
import { createRouter } from '@tanstack/react-router';
import { setupRouterSsrQueryIntegration } from '@tanstack/react-router-ssr-query';
import { ErrorPage, NotFoundPage } from './components/problem-pages.tsx';
import './lib/field-messages.ts';
import { routeTree } from './routeTree.gen.ts';

/** Start calls this for every request on the server, and once in the browser. */
export function getRouter() {
  // When the session has ended, the page asks who is signed in and leads to the sign-in.
  const onError = (error: unknown) => {
    if (!(error instanceof Refused && error.status === 401)) return;
    queryClient.removeQueries({ queryKey: ['session'] });
    void router.invalidate();
  };
  const queryClient = new QueryClient({
    queryCache: new QueryCache({ onError }),
    mutationCache: new MutationCache({ onError }),
    defaultOptions: {
      // What was sent, such as a password, is forgotten with the form it came from.
      mutations: { gcTime: 0 },
      queries: {
        staleTime: 10_000,
        // A refusal stays one, however often it is asked.
        retry: (failures, error) => failures < 2 && !(error instanceof Refused && error.status < 500),
      },
    },
  });
  const router = createRouter({
    routeTree,
    context: { queryClient },
    scrollRestoration: true,
    defaultPreload: 'intent',
    // How fresh data is, is decided by its query.
    defaultPreloadStaleTime: 0,
    defaultErrorComponent: ErrorPage,
    defaultNotFoundComponent: NotFoundPage,
  });
  setupRouterSsrQueryIntegration({ router, queryClient });
  return router;
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof getRouter>;
  }
}
