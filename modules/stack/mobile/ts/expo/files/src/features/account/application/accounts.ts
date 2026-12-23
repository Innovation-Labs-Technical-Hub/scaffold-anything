import type { NewAccount, Session, SignIn } from '@repo/sample-service-contract';
import { mutationOptions, queryOptions } from '@tanstack/react-query';

/** Somebody who is signed in. */
export type Member = Session['user'];

/** What this feature needs from outside. The session itself never comes in here. */
export interface Accounts {
  /** Who is signed in, or nobody. */
  current(): Promise<Member | null>;
  signIn(body: SignIn): Promise<void>;
  signUp(body: NewAccount): Promise<void>;
  signOut(): Promise<void>;
  askForNewPassword(body: { email: string }): Promise<void>;
}

const SESSION = ['session'];

export const memberQuery = (accounts: Accounts) =>
  queryOptions({ queryKey: SESSION, queryFn: () => accounts.current(), staleTime: 60_000 });

export const signIn = (accounts: Accounts) =>
  mutationOptions({
    mutationFn: (body: SignIn) => accounts.signIn(body),
    onSuccess: (_none, _body, _before, { client }) => client.invalidateQueries({ queryKey: SESSION }),
  });

export const signOut = (accounts: Accounts) =>
  mutationOptions({
    mutationFn: () => accounts.signOut(),
    // Also when the service did not hear of it: this phone has forgotten the
    // session, and nothing of this user stays in memory for the next one.
    onSettled: (_none, _error, _body, _before, { client }) => {
      client.setQueryData(SESSION, null);
      client.removeQueries({ predicate: ({ queryKey }) => queryKey[0] !== SESSION[0] });
      client.getMutationCache().clear();
    },
  });
