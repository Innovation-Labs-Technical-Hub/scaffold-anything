import '@tanstack/react-start/server-only';
import { z } from 'zod';

const Origin = z.url({ protocol: /^https?$/ }).transform((url) => new URL(url).origin);

/** Where the server of this app reaches the API. Browsers never learn it. */
export const apiOrigin = () => Origin.parse(process.env.API_ORIGIN ?? 'http://127.0.0.1:3001');
