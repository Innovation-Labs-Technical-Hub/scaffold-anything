import { Refused } from '@repo/sample-service-contract';
import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query';

/** `onSessionEnded` hears that the service does not know the session any more. */
export function createQueryClient(onSessionEnded: (client: QueryClient) => void) {
  const onError = (error: unknown) => {
    if (error instanceof Refused && error.status === 401) onSessionEnded(client);
  };
  const client = new QueryClient({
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
  return client;
}
