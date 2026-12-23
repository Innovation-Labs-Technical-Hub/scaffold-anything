import '@tanstack/react-start/server-only';
import { z } from 'zod';

const Origin = z.url({ protocol: /^https?$/ }).transform((url) => new URL(url).origin);

type Send = (url: string, init: RequestInit) => Promise<Response>;

let send: Send = (url, init) => fetch(url, init);

/** For a place where the API is not reached over the network: src/worker.ts. */
export function reachApiThrough(other: Send) {
  send = other;
}

/** Asks the API from the server of this app. Browsers never learn where it is. */
export const askApi: Send = (path, init) =>
  send(`${Origin.parse(process.env.API_ORIGIN ?? 'http://127.0.0.1:3001')}${path}`, init);
