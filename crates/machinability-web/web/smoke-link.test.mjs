// The linked parts of the smoke tests (smoke-link.mjs, CamCraftLabs#429) are still the files in this
// repository: the smoke tests compare a part at a fixed commit with expected.json, which follows the
// working tree. And a busy answer of GitHub's file host is asked for again, a bounded number of times
// (CamCraftLabs#1199), then the file that Node got stands in for it (CamCraftLabs#1333). Original code; Node 20 or later, no packages, no network.
// Usage: node --test crates/machinability-web/web/smoke-link.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { MOLD_PART, SHARP, localAnswers, openLink, pinnedFile } from "./smoke-link.mjs";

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
async function opened(answers, { errors = [], more = [], standIn = null } = {}) {
  const slept = [];
  let tries = 0;
  const open = async () => {
    tries += 1;
    if (answers[tries - 1] === BUSY) errors.push(BUSY_LINE, ...more);
  };
  const status = await openLink(open, async () => answers[tries - 1], errors, { waits: [1, 2], sleep: async (ms) => slept.push(ms), standIn });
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

test("a busy answer that stays, with a stand-in: one more try, and only one", async () => {
  let stood = 0;
  const standIn = async () => {
    stood += 1;
  };
  const good = await opened([BUSY, BUSY, BUSY, "rib.step: 1 problem"], { standIn, more: ["uncaught: TypeError"] });
  assert.deepEqual(good, { status: "rib.step: 1 problem", tries: 4, slept: [1, 2], errors: Array(3).fill("uncaught: TypeError") });
  assert.equal(stood, 1);
  const bad = await opened([BUSY, BUSY, BUSY, BUSY, "rib.step: 1 problem"], { standIn });
  assert.deepEqual(bad, { status: BUSY, tries: 4, slept: [1, 2], errors: [BUSY_LINE] });
  assert.equal(stood, 2);
});

test("the stand-in is not used before the waits are over", async () => {
  const r = await opened([BUSY, "rib.step: 1 problem"], { standIn: () => assert.fail("too early") });
  assert.equal(r.tries, 2);
});

test("local answers: the file, its status and who may read it, for the chosen addresses only", async () => {
  const sent = [];
  let paused = null;
  const api = {
    on: (h) => {
      paused = (url) => h({ method: "Fetch.requestPaused", params: { requestId: url, request: { url } } });
    },
    send: async (method, params) => sent.push([method, params]),
  };
  const local = localAnswers(api);
  await local.serve("https://a.example/p", { bytes: "", allow: "*", status: 503 });
  await local.serve("https://b.example/p", { bytes: "closed", allow: null });
  assert.deepEqual(sent.pop(), ["Fetch.enable", { patterns: [{ urlPattern: "https://a.example/p" }, { urlPattern: "https://b.example/p" }] }]);
  const allowed = [{ name: "Access-Control-Allow-Origin", value: "*" }];
  const answer = (url) => {
    paused(url);
    const [method, { responseCode, body, responseHeaders }] = sent.pop();
    return [method, responseCode, Buffer.from(body, "base64").toString(), responseHeaders];
  };
  assert.deepEqual(answer("https://a.example/p"), ["Fetch.fulfillRequest", 503, "", allowed]);
  assert.deepEqual(answer("https://b.example/p"), ["Fetch.fulfillRequest", 200, "closed", []]);
  await local.serve("https://a.example/p", { bytes: new Uint8Array([112, 97]), allow: "*" });
  assert.deepEqual(answer("https://a.example/p"), ["Fetch.fulfillRequest", 200, "pa", allowed]);
  assert.deepEqual(local.asked, ["https://a.example/p", "https://b.example/p", "https://a.example/p"]);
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
    const standIn = () => assert.fail(`no stand-in for: ${s}`);
    assert.deepEqual(await opened([s, "rib.step: 1 problem"], { standIn }), { status: s, tries: 1, slept: [], errors: [] });
  }
});

test("the pinned file: 429 and 5xx are asked for again, a bounded number of times, and 404 is not", async () => {
  const from = async (statuses) => {
    let tries = 0;
    const get = async () => new Response("part", { status: statuses[tries++], headers: { "Access-Control-Allow-Origin": "*" } });
    const got = await pinnedFile("https://x.example/p", { get, waits: [1, 2], sleep: async () => {} }).then((f) => `${new TextDecoder().decode(f.bytes)}, for ${f.allow}`, (e) => e.message);
    return [got, tries];
  };
  assert.deepEqual(await from([429, 503, 200]), ["part, for *", 3]);
  assert.deepEqual(await from([503, 503, 503, 200]), ["https://x.example/p: HTTP 503, asked 3 time(s)", 3]);
  assert.deepEqual(await from([404, 200]), ["https://x.example/p: HTTP 404, asked 1 time(s)", 1]);
});
