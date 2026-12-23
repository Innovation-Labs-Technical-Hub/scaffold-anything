import type { NewAccount, SignIn } from '@repo/sample-service-contract';
import { Session } from '@repo/sample-service-contract';
import { queryOptions } from '@tanstack/react-query';
import { z } from 'zod';
import { request } from '../../lib/request.ts';

/** Who is signed in, or nobody. */
export const sessionQuery = queryOptions({
  queryKey: ['session'],
  queryFn: ({ signal }) => request(Session.nullable(), '/api/auth/get-session', { signal }),
  staleTime: 60_000,
});

const done = z.unknown();

export const signIn = (body: SignIn) =>
  request(done, '/api/auth/sign-in/email', { method: 'POST', body: { ...body, callbackURL: '/sign-in' } });

export const signUp = (body: NewAccount) =>
  request(done, '/api/auth/sign-up/email', { method: 'POST', body: { ...body, callbackURL: '/sign-in' } });

export const signOut = () => request(done, '/api/auth/sign-out', { method: 'POST', body: {} });

export const askForNewPassword = (body: { email: string }) =>
  request(done, '/api/auth/request-password-reset', {
    method: 'POST',
    body: { ...body, redirectTo: '/new-password' },
  });

export const setNewPassword = (body: { token: string; newPassword: string }) =>
  request(done, '/api/auth/reset-password', { method: 'POST', body });
