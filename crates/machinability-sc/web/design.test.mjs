// Tests of the design reader's page side (design.js) with a worker that the test plays, and of the
// engine's parts (pack.mjs, join.js), CamCraftLabs#430. They need no build. The real engine is tested
// by crates/machinability-web/web/test-designs.mjs and smoke-designs.mjs.
// Original code; Node 22 or later, no packages.
// Usage: node --test crates/machinability-sc/web/design.test.mjs

import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import test from "node:test";
import { PART_BYTES, SOURCES, pack, sourceFiles, stamp } from "../pack.mjs";
import { createDesignReader, progressText } from "./design.js";
import { joined } from "./join.js";

// Workers that the test plays: each has its messages in `sent` and answers with say(data).
function play(options = {}) {
  const workers = [];
  const makeWorker = () => {
    const w = { sent: [], ended: false, postMessage: (m) => w.sent.push(m), terminate: () => (w.ended = true) };
    w.say = (data) => w.onmessage({ data });
    workers.push(w);
    return w;
  };
  return { workers, reader: createDesignReader({ makeWorker, ...options }) };
}
const STEP = new Uint8Array([1, 2, 3]);

test("no worker before the first design; one worker for all designs", async () => {
  const { workers, reader } = play();
  assert.equal(workers.length, 0);
  for (const id of [1, 2]) {
    const phases = [];
    const answer = reader.toStep(new Uint8Array([id]), (p) => phases.push(p.phase));
    const [w] = workers;
    assert.equal(w.sent.at(-1).id, id);
    if (id === 1) w.say({ kind: "load", got: 5, of: 10 });
    w.say({ kind: "read", id });
    w.say({ kind: "done", id, ok: true, step: STEP });
    assert.deepEqual(await answer, { ok: true, step: STEP });
    assert.deepEqual(phases, id === 1 ? ["load", "read"] : ["read"]);
  }
  assert.equal(workers.length, 1);
});

test("an error of the design is its answer, and the engine goes on", async () => {
  const { workers, reader } = play();
  const answer = reader.toStep(STEP);
  workers[0].say({ kind: "read", id: 1 });
  workers[0].say({ kind: "done", id: 1, ok: false, error: "SolidCraft cannot open the design: x" });
  assert.deepEqual(await answer, { ok: false, error: "SolidCraft cannot open the design: x" });
  assert.equal(workers[0].ended, false);
});

test("an engine that stopped or did not load is replaced for the next design", async () => {
  const { workers, reader } = play();
  const first = reader.toStep(STEP);
  workers[0].say({ kind: "done", id: 1, ok: false, error: "SolidCraft stopped on this design (unreachable)", restart: true });
  assert.match((await first).error, /stopped on this design/);
  assert.equal(workers[0].ended, true);
  const second = reader.toStep(STEP);
  assert.equal(workers.length, 2);
  workers[1].onerror({ message: "404" });
  assert.deepEqual(await second, { ok: false, error: "the design reader did not start (404)" });
  assert.equal(workers[1].ended, true);
  const none = createDesignReader({ makeWorker: () => { throw new Error("no workers here"); } });
  assert.match((await none.toStep(STEP)).error, /did not start \(no workers here\)/);
});

test("a design that never ends is stopped: no hang", async () => {
  const { workers, reader } = play({ readMs: 20 });
  const answer = reader.toStep(STEP);
  workers[0].say({ kind: "read", id: 1 });
  assert.match((await answer).error, /did not finish this design in/);
  assert.equal(workers[0].ended, true);
});

test("a download that stands still is given up; one that goes on is not", async () => {
  const { workers, reader } = play({ quietMs: 60 });
  let over = false;
  const answer = reader.toStep(STEP).finally(() => (over = true));
  for (let got = 1; got <= 5; got += 1) {
    await new Promise((r) => setTimeout(r, 25));
    workers[0].say({ kind: "load", got, of: 10 });
  }
  assert.equal(over, false, "125 ms with a piece every 25 ms");
  assert.match((await answer).error, /did not load \(nothing came for/);
  assert.equal(workers[0].ended, true);
});

test("a newer design takes the place of the one before", async () => {
  const { workers, reader } = play();
  // While the engine loads, the same worker goes on with the newer design.
  const first = reader.toStep(STEP);
  const second = reader.toStep(STEP);
  assert.match((await first).error, /newer design/);
  assert.equal(workers.length, 1);
  // While the engine works on a design, only a new worker can take the newer one.
  workers[0].say({ kind: "read", id: 2 });
  const third = reader.toStep(STEP);
  assert.match((await second).error, /newer design/);
  assert.deepEqual([workers.length, workers[0].ended], [2, true]);
  workers[0].say({ kind: "done", id: 2, ok: true, step: STEP }); // a late answer of the old worker
  workers[1].say({ kind: "read", id: 3 });
  workers[1].say({ kind: "done", id: 3, ok: true, step: new Uint8Array([9]) });
  assert.deepEqual(await third, { ok: true, step: new Uint8Array([9]) });
});

test("the status line tells how much of the engine came, then that the design is read", () => {
  assert.equal(
    progressText("a.sc", { phase: "load", got: 12.5 * 1024 * 1024, of: 38.2 * 1024 * 1024 }),
    "Loading the SolidCraft design reader for a.sc (a large file, fetched for the first design): 12 of 39 MB...",
  );
  assert.equal(progressText("a.sc", { phase: "load" }), "Loading the SolidCraft design reader for a.sc (a large file, fetched for the first design)...");
  assert.equal(progressText("a.sc", { phase: "read" }), "Making a.sc into STEP with SolidCraft...");
});

// The engine's parts.
const bytes = new Uint8Array(randomBytes(50_000)); // random: gzip does not make it smaller
const read = async (stream) => new Uint8Array(await new Response(stream).arrayBuffer());

test("the parts are under the limit of Pages, and joined they are the module", async () => {
  assert.ok(PART_BYTES < 25 * 1024 * 1024);
  const { parts, js } = pack(Buffer.from(bytes), [], 10_000);
  assert.ok(parts.length > 1 && parts.every((p) => p.length <= 10_000));
  const total = parts.reduce((n, p) => n + p.length, 0);
  assert.match(js, new RegExp(`export const BYTES = ${total};`));
  // Links in the form that scripts/site/versions.py gives a content hash.
  assert.equal([...js.matchAll(/new URL\("\.\/engine\.\d+\.bin", import\.meta\.url\)/g)].length, parts.length);
  const seen = [];
  const get = async (i) => new Response(parts[i]);
  const stream = joined(parts.map((_, i) => i), total, get, (got, of) => seen.push([got, of]));
  assert.deepEqual(await read(stream.pipeThrough(new DecompressionStream("gzip"))), bytes);
  assert.deepEqual(seen.at(-1), [total, total]);
});

test("a part that does not come, or is cut off, is an error and not a hang", async () => {
  const get = async (i) => (i === 1 ? new Response("no", { status: 404 }) : new Response("abc"));
  await assert.rejects(read(joined([0, 1], 6, get)), /part 2 of 2: HTTP 404/);
  await assert.rejects(read(joined([0], 6, get)), /3 bytes, not 6/);
});

test("a module with a path of the build machine in it is refused", () => {
  assert.throws(() => pack(Buffer.from("x /build/me/src/a.rs"), ["/build/me"]), /path of the build machine/);
  assert.equal(pack(Buffer.from("x /cargo/a.rs"), ["/build/me", ""]).parts.length, 1);
});

test("the stamp covers the engine's sources, and CI's cache key names the same files", () => {
  const files = sourceFiles();
  for (const f of ["Cargo.toml", "Cargo.lock", "src/lib.rs", "src/abi.rs"]) assert.ok(files.includes(f), f);
  assert.match(stamp(), /^[0-9a-f]{64}$/);
  const action = readFileSync(new URL("../../../.github/actions/design-reader/action.yml", import.meta.url), "utf8");
  const keyed = [...action.match(/hashFiles\(([^)]*)\)/)[1].matchAll(/'crates\/machinability-sc\/([^']+)'/g)].map((m) => m[1]);
  assert.deepEqual(keyed, SOURCES);
});
