// Keeps the files coding agents read in step with their one source:
// AGENTS.md and .agents/skills/. Needs nothing but Node.js.
//
//   node tools/agent-files.mjs check   fails when something is out of step
//   node tools/agent-files.mjs sync    writes the copies

import {
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
  rmdirSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const SOURCE = ".agents/skills";
const COPY = ".claude/skills";
const IMPORT = "@AGENTS.md\n";
const REPAIR = "run `npm --prefix tools run sync:agents`";
// Some agents stop reading instructions after this many bytes.
const INSTRUCTIONS_MAX_BYTES = 32 * 1024;
const NAME = /^[a-z0-9]+(-[a-z0-9]+)*$/;

const at = (path) => join(root, ...path.split("/"));
const exists = (path) => existsSync(at(path));
const read = (path) => readFileSync(at(path));

const isFile = (path) => statSync(at(path), { throwIfNoEntry: false })?.isFile() ?? false;
const isDirectory = (path) => statSync(at(path), { throwIfNoEntry: false })?.isDirectory() ?? false;
const isLink = (path) => lstatSync(at(path), { throwIfNoEntry: false })?.isSymbolicLink() ?? false;

/** Every file below `directory`, as paths relative to the repository. */
function files(directory) {
  if (!isDirectory(directory)) return [];
  return readdirSync(at(directory))
    .sort()
    .flatMap((name) => {
      const path = `${directory}/${name}`;
      return lstatSync(at(path)).isDirectory() ? files(path) : [path];
    });
}

/** The names of the skills in the source. */
function skillNames() {
  const names = isDirectory(SOURCE) ? readdirSync(at(SOURCE)) : [];
  return names.filter((name) => !name.startsWith(".")).sort();
}

/** The value of a top-level key in the front matter of a skill. */
function field(text, key) {
  const lines = text.split(/\r?\n/);
  const end = lines.indexOf("---", 1);
  if (lines[0] !== "---" || end < 0) return undefined;
  const front = lines.slice(1, end);
  const start = front.findIndex((line) => line.startsWith(`${key}:`));
  if (start < 0) return undefined;
  const value = front[start].slice(key.length + 1).trim();
  if (!/^[>|]/.test(value)) return value.replace(/^(["'])(.*)\1$/, "$2");
  const block = [];
  for (const line of front.slice(start + 1)) {
    if (line.trim() !== "" && !/^\s/.test(line)) break;
    block.push(line.trim());
  }
  return block.join(" ").trim();
}

function skillProblems(name) {
  const directory = `${SOURCE}/${name}`;
  if (!lstatSync(at(directory)).isDirectory()) return [`${directory}: a skill is a directory`];
  const links = files(directory).filter(isLink);
  if (links.length > 0) return links.map((path) => `${path}: a skill holds plain files, not links`);
  const path = `${directory}/SKILL.md`;
  if (!isFile(path)) return [`${directory}: SKILL.md is missing`];
  const text = read(path).toString("utf8");
  const problems = [];
  if (field(text, "name") !== name) {
    problems.push(`${path}: \`name\` must be \`${name}\`, like the directory`);
  }
  if (!NAME.test(name) || name.length > 64) {
    problems.push(`${directory}: a name is at most 64 lowercase letters, digits and single hyphens`);
  }
  const description = field(text, "description") ?? "";
  if (description === "") problems.push(`${path}: \`description\` is missing`);
  if ([...description].length > 1024) {
    problems.push(`${path}: \`description\` is longer than 1024 characters`);
  }
  return problems;
}

/** What is wrong with the sources themselves. No sync can repair it. */
function sourceProblems() {
  const problems = [];
  if (!isFile("AGENTS.md")) {
    problems.push("AGENTS.md: is missing; it is the only instruction file");
  } else if (read("AGENTS.md").length > INSTRUCTIONS_MAX_BYTES) {
    problems.push("AGENTS.md: is larger than 32 KiB; move procedures into skills");
  }
  if (!isLink("CLAUDE.md") && isFile("CLAUDE.md") && read("CLAUDE.md").toString("utf8") !== IMPORT) {
    problems.push("CLAUDE.md: must hold only `@AGENTS.md`; move its content into AGENTS.md");
  }
  return [...problems, ...skillNames().flatMap(skillProblems)];
}

/** What stands where a sync writes: links, which lead elsewhere, files where
 * directories belong, and directories where files belong. */
function obstacles() {
  const directories = [".claude", COPY];
  const written = ["CLAUDE.md"];
  const present = [];
  if (directories.every((path) => !exists(path) || (isDirectory(path) && !isLink(path)))) {
    for (const name of skillNames()) {
      const copy = `${COPY}/${name}`;
      directories.push(copy);
      if (isLink(copy) || !isDirectory(copy)) continue;
      present.push(...files(copy));
      written.push(...files(`${SOURCE}/${name}`).map((path) => COPY + path.slice(SOURCE.length)));
    }
  }
  const links = new Set([...directories, ...written, ...present].filter(isLink));
  return [
    ...[...links].map((path) => `${path}: is a link, and the sync writes only plain files; remove the link`),
    ...directories
      .filter((path) => isFile(path) && !links.has(path))
      .map((path) => `${path}: is a file where a directory belongs; move it away`),
    ...written
      .filter((path) => isDirectory(path) && !links.has(path))
      .map((path) => `${path}: is a directory where a file belongs; move it away`),
  ];
}

/** What differs between the source and its copy. */
function differences() {
  const found = [];
  if (!exists("CLAUDE.md")) {
    found.push({ path: "CLAUDE.md", bytes: Buffer.from(IMPORT), problem: "is missing" });
  }
  const sources = files(SOURCE).filter((path) => !path.slice(SOURCE.length + 1).startsWith("."));
  const expected = new Set();
  for (const source of sources) {
    const path = COPY + source.slice(SOURCE.length);
    expected.add(path);
    const bytes = read(source);
    if (!exists(path)) {
      found.push({ path, bytes, problem: "is missing" });
    } else if (!read(path).equals(bytes)) {
      found.push({ path, bytes, problem: `differs from ${source}` });
    }
  }
  for (const path of files(COPY)) {
    if (expected.has(path)) continue;
    const skill = path.split("/")[2];
    // A skill without any source may be somebody's work: never removed.
    const known = exists(`${SOURCE}/${skill}`);
    found.push({ path, known, problem: known ? "has no source" : `belongs in ${SOURCE}/${skill}` });
  }
  return found;
}

function fail(problems) {
  for (const problem of problems) console.error(problem);
  process.exit(1);
}

const command = process.argv[2];
if (command === "check") {
  const problems = [...sourceProblems(), ...obstacles()];
  // What is behind a link says nothing about the copy.
  if (obstacles().length === 0) {
    for (const { path, problem, bytes, known } of differences()) {
      if (bytes) problems.push(`${path}: ${problem}; ${REPAIR}`);
      else if (known) problems.push(`${path}: ${problem}; move it to ${SOURCE} to keep it, a sync removes it`);
      else problems.push(`${path}: ${problem}; move it and sync`);
    }
  }
  if (problems.length > 0) fail(problems);
  console.log("Agent files are in step with their source.");
} else if (command === "sync") {
  const problems = [...sourceProblems(), ...obstacles()];
  if (problems.length > 0) fail(["Nothing was written:", ...problems]);
  const left = [];
  // Files without a source go first: one can stand where a directory belongs.
  const found = differences().sort((a, b) => Boolean(a.bytes) - Boolean(b.bytes));
  for (const { path, bytes, known, problem } of found) {
    if (bytes) {
      mkdirSync(dirname(at(path)), { recursive: true });
      writeFileSync(at(path), bytes);
      console.log(`wrote ${path}`);
    } else if (known) {
      rmSync(at(path));
      for (let up = dirname(at(path)); readdirSync(up).length === 0; up = dirname(up)) rmdirSync(up);
      console.log(`removed ${path}`);
    } else {
      left.push(`${path}: ${problem}; move it and sync`);
    }
  }
  if (left.length > 0) fail(left);
} else {
  fail(["Usage: node tools/agent-files.mjs <check|sync>"]);
}
