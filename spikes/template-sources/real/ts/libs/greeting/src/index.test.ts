import assert from "node:assert/strict";
import { test } from "node:test";
import { greet } from "./index.ts";

test("greet names the person and the project", () => {
  assert.equal(greet("Ada"), "Hello Ada, from scaffold-sample");
});
