// Validates the specs of this repository with the pinned OpenSpec, without
// its telemetry.

import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const tools = dirname(fileURLToPath(import.meta.url));
const directory = join(tools, "node_modules", "@fission-ai", "openspec");

if (!existsSync(directory)) {
  console.error("OpenSpec is not installed: run `npm ci --prefix tools --ignore-scripts` once.");
  process.exit(1);
}

const { bin } = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
const program = join(directory, typeof bin === "string" ? bin : bin.openspec);
const result = spawnSync(
  process.execPath,
  [program, "validate", "--all", "--strict", "--no-interactive"],
  {
    cwd: dirname(tools),
    env: { ...process.env, OPENSPEC_TELEMETRY: "0", DO_NOT_TRACK: "1" },
    stdio: "inherit",
  },
);
process.exit(result.status ?? 1);
