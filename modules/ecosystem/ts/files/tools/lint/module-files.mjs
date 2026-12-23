// Finds what no linter reports by itself: comments that silence it, files it
// passes over, and settings that make it read something else than what runs.
import { existsSync, readdirSync, readFileSync } from 'node:fs';

const SILENCERS = /biome-ignore|eslint-disable|@ts-(ignore|expect-error|nocheck)|\/\/\/\s*<(reference|amd)/;
const CONSTRUCTOR = /\bconstructor\b(?!\s*\()/;

const NOT_OURS = new Set(['node_modules', 'dist', '.turbo', '.output', '.wrangler']);

/** Every file below, also in hidden directories. */
const find = (directory) =>
  readdirSync(directory, { withFileTypes: true })
    .filter(({ name }) => !NOT_OURS.has(name))
    .flatMap((entry) => {
      const path = `${directory}/${entry.name}`;
      return entry.isDirectory() ? find(path) : [path];
    });

const lines = (file, pattern, why) =>
  readFileSync(file, 'utf8')
    .split('\n')
    .flatMap((line, index) => (pattern.test(line) ? [`${file}:${index + 1}: ${why}: ${line.trim()}`] : []));

/** What is wrong with a file of a module. */
function inModule(file) {
  if (/\.([cm]?jsx?|[cm]ts|wasm|node)$/.test(file)) return [`${file}: a module has its code in .ts files`];
  // A test is not part of the module, and may expect a type error.
  if (!/\.tsx?$/.test(file) || /\.test\.tsx?$/.test(file)) return [];
  if (/\.gen\.tsx?$|\.d\.ts$/.test(file)) return [`${file}: the checks pass over files with this name`];
  return [
    ...lines(file, SILENCERS, 'a module may not silence a check'),
    ...lines(file, CONSTRUCTOR, 'it leads to code made from text'),
  ];
}

/** Settings that only one of the checks would follow. */
function setting(file) {
  if (/\/biome\.jsonc?$/.test(file)) return [`${file}: the lint rules are in biome.jsonc at the root`];
  // One of these can extend another one, whatever that is called.
  if (/\.jsonc?$/.test(file)) {
    return lines(file, /"(paths|baseUrl|rootDirs)"/, 'the boundary check does not follow this');
  }
  return [];
}

const files = ['apps', 'services', 'libs'].filter((name) => existsSync(name)).flatMap(find);
const MODULES = /^(services\/[^/]+\/(modules\/[^/]+|contract)|libs\/core\/ts\/kernel)\//;
const found = [...files, 'tsconfig.base.json'].flatMap((file) => [
  ...setting(file),
  ...(MODULES.test(file) ? inModule(file) : []),
]);
if (found.length > 0) {
  console.error(`These lead around the checks (.principles/typescript.md):\n${found.join('\n')}`);
  process.exit(1);
}
