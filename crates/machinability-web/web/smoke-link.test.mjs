// The linked parts of the smoke tests (smoke-link.mjs, CamCraftLabs#429) are still the files in this
// repository: the smoke tests compare a part at a fixed commit with expected.json, which follows the
// working tree. Original code; Node 20 or later, no packages, no network.
// Usage: node --test crates/machinability-web/web/smoke-link.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { MOLD_PART, SHARP } from "./smoke-link.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../../..");

// The id that git gives a file's content.
const blobId = (bytes) => createHash("sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex");

for (const part of [SHARP, MOLD_PART]) {
  test(`${part.name}: the file at the linked commit is the one in the working tree`, async () => {
    assert.ok(part.url.endsWith(`/${part.path}`), part.url);
    assert.equal(part.path.split("/").pop(), part.name);
    assert.equal(blobId(await readFile(join(ROOT, part.path))), part.blob, `${part.path} changed: move the commit in smoke-link.mjs`);
  });
}
