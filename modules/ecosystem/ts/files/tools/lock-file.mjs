// Says what to do when the lock file is missing. Without it, every install
// could bring other versions.
import { existsSync } from 'node:fs';

if (!existsSync('bun.lock')) {
  console.error('bun.lock is missing. Run `mise run setup` or `bun install` once, and commit the file it writes.');
  process.exit(1);
}
