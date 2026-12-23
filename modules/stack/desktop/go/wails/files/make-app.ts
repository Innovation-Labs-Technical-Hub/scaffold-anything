// Makes the program for the system this runs on. With `--start`, makes the one for
// development and opens it.

import { resolve } from 'node:path';
import { isWindows, program, started } from './program.ts';

const { WEB_ORIGIN = 'http://localhost:3000' } = process.env;

function run(...command: string[]) {
  const { exitCode } = Bun.spawnSync(command, { stdio: ['inherit', 'inherit', 'inherit'] });
  if (exitCode !== 0) process.exit(exitCode || 1);
}

if (process.argv.includes('--start')) {
  run('go', 'build', '-o', started, '.');
  run(resolve(started));
} else {
  const linked = ['-s', '-w', `-X main.webOrigin=${WEB_ORIGIN}`];
  // Otherwise Windows opens a console next to the window.
  if (isWindows) linked.push('-H windowsgui');
  run('go', 'build', '-tags', 'production', '-trimpath', '-ldflags', linked.join(' '), '-o', program, '.');
  console.log(`Made ${resolve(program)} for ${WEB_ORIGIN}`);
}
