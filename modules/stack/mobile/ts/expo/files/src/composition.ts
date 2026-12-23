import { createClient, requestThrough } from '@repo/sample-service-contract';
import { Platform } from 'react-native';
import { expo } from '../app.json';
import { betterAuthAccounts } from './features/account/adapters/better-auth-accounts.ts';
import { apiOrigin } from './platform/api-origin.ts';
import { fetchAs, sendTo } from './platform/send.ts';
import { sessionStore } from './platform/session-store.ts';

// Who gets what. This file is the only place that knows every adapter, and the
// screens get what is here as arguments.
const { scheme } = expo;
const origin = apiOrigin(process.env.EXPO_PUBLIC_API_ORIGIN, {
  isDevelopment: __DEV__,
  platform: Platform.OS,
});
const fetchAsApp = fetchAs(scheme, (input, init) => fetch(input, init));
const session = betterAuthAccounts({ origin, scheme, storage: sessionStore, fetch: fetchAsApp });

export const { accounts } = session;
export const { projects, tasks } = createClient(
  requestThrough(sendTo({ origin, fetch: fetchAsApp, cookie: session.cookie })),
);
