// The app on Cloudflare Workers. Files are answered before this runs.

import { reachApiThrough } from './lib/api.ts';
import server from './server.ts';

interface Bindings {
  /** The service, which has no address of its own. */
  API: { fetch: (url: string, init: RequestInit) => Promise<Response> };
}

export default {
  fetch(request: Request, { API }: Bindings) {
    reachApiThrough((url, init) => API.fetch(url, init));
    // Cloudflare sets this header, whatever a client sent.
    const address = request.headers.get('cf-connecting-ip') ?? undefined;
    return server.fetch(request, { context: { address } });
  },
};
