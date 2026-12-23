import { createClient, requestThrough } from '@repo/sample-service-contract';
import { createIsomorphicFn } from '@tanstack/react-start';
import { appendResponseHeader, getRequestHeader } from '@tanstack/react-start/server';
import { askApi } from './api.ts';

const send = createIsomorphicFn()
  // The browser asks its own website, which passes the request on: src/server.ts.
  .client((path: string, init: RequestInit) => fetch(path, init))
  // The server asks for the user whose page it is making.
  .server(async (path: string, init: RequestInit) => {
    const headers = new Headers(init.headers);
    const cookie = getRequestHeader('cookie');
    if (cookie) headers.set('cookie', cookie);
    const answer = await askApi(path, { ...init, headers });
    // A session that was just extended comes with a new cookie.
    for (const renewed of answer.headers.getSetCookie()) appendResponseHeader('set-cookie', renewed);
    return answer;
  });

/** Asks the API with a shape of the contract, for what has no call there: the accounts. */
export const request = requestThrough(send);

/** Every call of the API. */
export const { projects, tasks } = createClient(request);
