import handler, { createServerEntry } from '@tanstack/react-start/server-entry';
import { apiOrigin } from './lib/api-origin.ts';
import { forward } from './lib/forward.ts';

declare module '@tanstack/react-start' {
  interface Register {
    /** The address of the client, from a server that knows it. */
    server: { requestContext: { address?: string | undefined } };
  }
}

// No other website may show this app in a frame, and none learns the
// addresses of its pages, which can hold a token from a mail.
const HEADERS = {
  'content-security-policy': "base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'",
  'referrer-policy': 'same-origin',
  'x-content-type-options': 'nosniff',
};

/** Answers every request that is not for a file, wherever the app runs. */
export default createServerEntry({
  async fetch(request, options) {
    if (new URL(request.url).pathname.startsWith('/api/'))
      return forward(request, apiOrigin(), options?.context?.address);
    const answer = await handler.fetch(request, options);
    const headers = new Headers(answer.headers);
    for (const [name, value] of Object.entries(HEADERS)) headers.set(name, value);
    // A page is made for one user, and nobody else may get it from a cache.
    if (!headers.has('cache-control')) headers.set('cache-control', 'private, no-store');
    return new Response(answer.body, { status: answer.status, statusText: answer.statusText, headers });
  },
});
