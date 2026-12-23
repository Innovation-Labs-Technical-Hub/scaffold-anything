// Writes `.env` for development from `.env.example`, with a secret of its own.
// An existing file is left as it is.

import { randomBytes } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';

const here = (name) => new URL(`../${name}`, import.meta.url);
const settings = readFileSync(here('.env.example'), 'utf8');
const secret = randomBytes(32).toString('base64url');

try {
  writeFileSync(here('.env'), settings.replace(/^AUTH_SECRET=$/m, `AUTH_SECRET=${secret}`), {
    flag: 'wx',
    mode: 0o600,
  });
  console.log('wrote .env');
} catch (error) {
  if (error.code !== 'EEXIST') throw error;
  console.log('.env is there already');
}
