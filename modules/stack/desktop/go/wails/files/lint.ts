// Lints the shell as it is made for each system, on any of them, and without the
// libraries of a window. Otherwise a file for macOS is checked on macOS only.

import { resolve } from 'node:path';

// The finished program for each system, and what the tests run with.
const BUILDS = [
  { GOOS: 'linux', tags: 'production,purego' },
  { GOOS: 'darwin', tags: 'production,purego' },
  { GOOS: 'windows', tags: 'production,purego' },
  { tags: 'server' },
];

interface Package {
  Dir: string;
  GoFiles?: string[];
  TestGoFiles?: string[];
  XTestGoFiles?: string[];
}

const checked = new Set<string>();
for (const { tags, ...system } of BUILDS) {
  const env = { ...process.env, ...system, CGO_ENABLED: '0' };
  const listed = Bun.spawnSync(['go', 'list', '-json', '-tags', tags, './...'], { env, stderr: 'inherit' });
  // It runs once at a time on a computer, and an editor may be using it: wait then.
  const command = ['golangci-lint', 'run', '--allow-serial-runners', '--build-tags', tags];
  const lint = Bun.spawnSync(command, {
    env,
    stdio: ['ignore', 'inherit', 'inherit'],
  });
  if (!listed.success || !lint.success) {
    console.error(`The code for ${system.GOOS ?? 'the tests'} breaks a rule.`);
    process.exit(1);
  }
  const packages: Package[] = JSON.parse(`[${listed.stdout.toString().replaceAll(/^\}\r?\n\{/gm, '},{')}]`);
  for (const { Dir, GoFiles = [], TestGoFiles = [], XTestGoFiles = [] } of packages) {
    for (const name of [...GoFiles, ...TestGoFiles, ...XTestGoFiles]) checked.add(resolve(Dir, name));
  }
}

// golangci-lint passes over such a file in silence: one for another build, or with C in it.
for (const file of new Bun.Glob('**/*.go').scanSync()) {
  if (file.startsWith('node_modules') || checked.has(resolve(file))) continue;
  console.error(`${file}: the lint cannot see this file. It has C in it, or lint.ts lacks its build.`);
  process.exitCode = 1;
}
