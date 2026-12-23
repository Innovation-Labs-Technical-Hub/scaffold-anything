// Makes the program for the system this runs on.

import { resolve } from 'node:path';
import { isWindows, program } from './program.ts';

const { WEB_ORIGIN = 'http://localhost:3000' } = process.env;

const linked = ['-s', '-w', `-X main.webOrigin=${WEB_ORIGIN}`];
// Otherwise Windows opens a console next to the window.
if (isWindows) linked.push('-H windowsgui');

const { exitCode } = Bun.spawnSync(
  ['go', 'build', '-tags', 'production', '-trimpath', '-ldflags', linked.join(' '), '-o', program, '.'],
  { stdio: ['inherit', 'inherit', 'inherit'] },
);
if (exitCode === 0) console.log(`Made ${resolve(program)} for ${WEB_ORIGIN}`);
process.exitCode = exitCode;
