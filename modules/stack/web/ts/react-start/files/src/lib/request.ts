import { createIsomorphicFn } from '@tanstack/react-start';
import { appendResponseHeader, getRequestHeader } from '@tanstack/react-start/server';
import { z } from 'zod';
import { apiOrigin } from './api-origin.ts';

/** The API said no. `code` is stable; `explain` makes a sentence of it. */
export class Refused extends Error {
  override name = 'Refused';
  readonly status: number;
  readonly code: string;
  constructor(status: number, code: string) {
    super(`${status} ${code}`);
    this.status = status;
    this.code = code;
  }
}

const send = createIsomorphicFn()
  // The browser asks its own website, which passes the request on: src/server.ts.
  .client((path: string, init: RequestInit) => fetch(path, init))
  // The server asks for the user whose page it is making.
  .server(async (path: string, init: RequestInit) => {
    const headers = new Headers(init.headers);
    const cookie = getRequestHeader('cookie');
    if (cookie) headers.set('cookie', cookie);
    const answer = await fetch(`${apiOrigin()}${path}`, { ...init, headers });
    // A session that was just extended comes with a new cookie.
    for (const renewed of answer.headers.getSetCookie()) appendResponseHeader('set-cookie', renewed);
    return answer;
  });

interface Asked {
  method?: 'GET' | 'POST' | 'PATCH';
  body?: object;
  signal?: AbortSignal;
}

/** Asks the API, and checks that the answer has the shape the contract promises. */
export async function request<Shape extends z.ZodType>(
  shape: Shape,
  path: string,
  { method = 'GET', body, signal }: Asked = {},
): Promise<z.output<Shape>> {
  const answer = await send(path, {
    method,
    ...(signal && { signal }),
    ...(body && { body: JSON.stringify(body), headers: { 'content-type': 'application/json' } }),
  });
  const content: unknown = await answer.json().catch(() => undefined);
  if (answer.ok) return shape.parse(content);
  const refusal = z.object({ code: z.string() }).safeParse(content);
  throw new Refused(answer.status, refusal.data?.code ?? 'unknown');
}
