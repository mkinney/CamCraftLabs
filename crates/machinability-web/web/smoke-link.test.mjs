// The linked parts of the smoke tests (smoke-link.mjs, CamCraftLabs#429) are still the files in this
// repository: the smoke tests compare a part at a fixed commit with expected.json, which follows the
// working tree. And a busy answer of GitHub's file host is asked for again, a bounded number of times
// (CamCraftLabs#1199). Original code; Node 20 or later, no packages, no network.
// Usage: node --test crates/machinability-web/web/smoke-link.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { MOLD_PART, SHARP, openLink, pinnedFile } from "./smoke-link.mjs";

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

const BUSY = "raw.githubusercontent.com did not give the file (HTTP 503). Check the link; only public files are read.";
const BUSY_LINE = "network: Failed to load resource: the server responded with a status of 503 ()";

// Opens a link whose tries give these status lines in turn; each busy one also writes to the console,
// with the lines of `more`.
async function opened(answers, { errors = [], more = [] } = {}) {
  const slept = [];
  let tries = 0;
  const open = async () => {
    tries += 1;
    if (answers[tries - 1] === BUSY) errors.push(BUSY_LINE, ...more);
  };
  const status = await openLink(open, async () => answers[tries - 1], errors, { waits: [1, 2], sleep: async (ms) => slept.push(ms) });
  return { status, tries, slept, errors };
}

test("a busy answer that turns good does not count, nor does its console line", async () => {
  const r = await opened([BUSY, BUSY, "rib.step: 1 problem"], { errors: ["earlier"] });
  assert.deepEqual(r, { status: "rib.step: 1 problem", tries: 3, slept: [1, 2], errors: ["earlier"] });
});

test("a busy answer that stays is the answer, with its console line", async () => {
  const r = await opened([BUSY, BUSY, BUSY, "rib.step: 1 problem"]);
  assert.deepEqual(r, { status: BUSY, tries: 3, slept: [1, 2], errors: [BUSY_LINE] });
});

test("another console error of a repeated try still counts", async () => {
  const r = await opened([BUSY, "rib.step: 1 problem"], { more: ["uncaught: TypeError"] });
  assert.deepEqual(r.errors, ["uncaught: TypeError"]);
});

test("any other answer counts at once", async () => {
  for (const s of [
    BUSY.replace("503", "404"),
    BUSY.replace("raw.githubusercontent.com", "open.example"),
    "raw.githubusercontent.com does not let this page read the file, or it did not answer. Download it, then drop it here.",
  ]) {
    assert.deepEqual(await opened([s, "rib.step: 1 problem"]), { status: s, tries: 1, slept: [], errors: [] });
  }
});

test("the pinned file: 429 and 5xx are asked for again, a bounded number of times, and 404 is not", async () => {
  const from = async (statuses) => {
    let tries = 0;
    const get = async () => new Response("part", { status: statuses[tries++] });
    const got = await pinnedFile("https://x.example/p", { get, waits: [1, 2], sleep: async () => {} }).then((b) => new TextDecoder().decode(b), (e) => e.message);
    return [got, tries];
  };
  assert.deepEqual(await from([429, 503, 200]), ["part", 3]);
  assert.deepEqual(await from([503, 503, 503, 200]), ["https://x.example/p: HTTP 503, asked 3 time(s)", 3]);
  assert.deepEqual(await from([404, 200]), ["https://x.example/p: HTTP 404, asked 1 time(s)", 1]);
});
