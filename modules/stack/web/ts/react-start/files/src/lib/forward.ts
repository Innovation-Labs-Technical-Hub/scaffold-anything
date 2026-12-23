import '@tanstack/react-start/server-only';
import { askApi } from './api.ts';

/** The header in which the API expects the address of the client. */
const ADDRESS = 'x-client-address';

// These belong to one connection, not to the request, and the address is
// ours to say: a client can send any header it likes.
const NOT_PASSED_ON = [
  ...['connection', 'keep-alive', 'proxy-connection', 'te', 'trailer', 'transfer-encoding', 'upgrade'],
  ...['host', 'content-length', ADDRESS],
];

/**
 * Passes a request for `/api/` on to the API. Browsers so talk to one origin
 * only: the session cookie stays on it, and the API needs no rules for others.
 */
export async function forward(request: Request, address?: string): Promise<Response> {
  const { pathname, search } = new URL(request.url);
  const headers = new Headers(request.headers);
  for (const name of NOT_PASSED_ON) headers.delete(name);
  // Otherwise fetch would unpack the answer, which still says it is packed.
  headers.set('accept-encoding', 'identity');
  if (address) headers.set(ADDRESS, address);
  const init: RequestInit & { duplex: 'half' } = {
    method: request.method,
    headers,
    body: request.body,
    duplex: 'half',
    // The browser has to see a redirect, and the cookies that come with it.
    redirect: 'manual',
    signal: request.signal,
  };
  try {
    return await askApi(`${pathname}${search}`, init);
  } catch (error) {
    if (request.signal.aborted) throw error;
    console.error(JSON.stringify({ level: 'error', event: 'the API does not answer' }));
    const problem = { title: 'The service does not answer', status: 502, code: 'api-unreachable' };
    return Response.json(problem, {
      status: 502,
      headers: { 'content-type': 'application/problem+json' },
    });
  }
}
