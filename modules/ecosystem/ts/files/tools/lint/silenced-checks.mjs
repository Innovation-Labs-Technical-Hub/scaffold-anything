// Finds comments that silence a check inside a module. Biome cannot report
// them itself: the comment would silence that report too.
import { globSync, readFileSync } from 'node:fs';

const SILENCERS = /biome-ignore|eslint-disable|@ts-(ignore|expect-error|nocheck)|\/\/\/\s*<(reference|amd)/;

const found = globSync('services/*/modules/*/src/**/*.{ts,tsx}').flatMap((file) =>
  readFileSync(file, 'utf8')
    .split('\n')
    .flatMap((line, index) => (SILENCERS.test(line) ? [`${file}:${index + 1}: ${line.trim()}`] : [])),
);
if (found.length > 0) {
  console.error(`A module may not silence a check (.principles/typescript.md):\n${found.join('\n')}`);
  process.exit(1);
}
