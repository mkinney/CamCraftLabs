// Tests of intent.js (CamCraftLabs#396): the machining intent that the SolidCraft plugin keeps in a
// design, read from a dropped .sc into the page's settings. Original code; Node 22 or later
// (DecompressionStream "deflate-raw"), no packages. The drop itself is checked in headless Chrome
// (smoke-intro.mjs).
// Usage: node --test crates/machinability-web/web/intent.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { DATA_PATH, MACHINES, checkIntent, intentNote, pageSettings, readIntent, zipEntry } from "./intent.js";
import { makeZip } from "./zip-make.mjs";

const TITANIUM = { material: "titanium-6al4v", machine: "4axis-b-reclamp", finish_ra: 0.8, tool_diameter: 12, stock: [90, 50, 25] };
const design = (doc, deflate = true) =>
  makeZip([
    { name: "container.json", data: '{"format":"solidcraft-container/1"}', deflate: true },
    { name: "document.json", data: '{"format":"solidcraft/14"}', deflate: true },
    { name: "plugins/machinability/meta.json", data: '{"plugin":"machinability","format":1}', deflate },
    { name: DATA_PATH, data: JSON.stringify(doc), deflate },
  ]);

test("the intent is read from the plugin's data in the design, stored or deflated", async () => {
  for (const deflate of [true, false]) {
    const r = await readIntent(design({ requirement: "score>=70", intent: TITANIUM }, deflate));
    assert.deepEqual(r, { intent: TITANIUM }, `deflate ${deflate}`);
  }
  // No stock: null.
  const { stock, ...none } = TITANIUM;
  assert.deepEqual((await readIntent(design({ intent: none }))).intent.stock, null);
});

test("a design without an intent, or a file that is no container, leaves the settings alone", async () => {
  assert.deepEqual(await readIntent(design({ requirement: "score>=70" })), { intent: null });
  assert.deepEqual(await readIntent(makeZip([{ name: "document.json", data: "{}", deflate: true }])), { intent: null });
  // A plain JSON design, the smoke test's fake drop ("PK" and no directory), an empty file.
  for (const bytes of [new TextEncoder().encode('{"format":"solidcraft/14"}'), new TextEncoder().encode("PK\u0003\u0004 a design"), new Uint8Array()]) {
    assert.deepEqual(await readIntent(bytes), { intent: null });
  }
});

test("the test designs of the repository are containers this reader walks", async () => {
  const bytes = new Uint8Array(readFileSync(new URL("../../../tools/solidcraft-parts/designs/clean.sc", import.meta.url)));
  const doc = zipEntry(bytes, "document.json");
  assert.ok(doc && doc.size > 0, "document.json is found in a SolidCraft design");
  assert.ok(zipEntry(bytes, "container.json"), "container.json too");
  assert.deepEqual(await readIntent(bytes), { intent: null }, "it keeps no plugin data");
});

test("an intent that does not read says why and changes nothing", async () => {
  for (const [bad, why] of [
    [{ ...TITANIUM, machine: "5axis" }, 'machine "5axis" is not one of'],
    [{ ...TITANIUM, tool_diameter: 0 }, "smallest tool"],
    [{ ...TITANIUM, finish_ra: "fine" }, "finish"],
    [{ ...TITANIUM, stock: [10, 20] }, "stock"],
    [{ ...TITANIUM, material: "" }, "no material"],
    ["3axis", "not an object"],
  ]) {
    const r = await readIntent(design({ intent: bad }));
    assert.equal(r.intent, null, JSON.stringify(bad));
    assert.ok(r.error.includes(why), `${JSON.stringify(bad)}: ${r.error}`);
  }
  const broken = makeZip([{ name: DATA_PATH, data: "{not json", deflate: false }]);
  assert.match((await readIntent(broken)).error, /not JSON/);
  assert.equal(checkIntent(TITANIUM).intent.machine, "4axis-b-reclamp");
});

test("each machine becomes the page's tool directions, rotary axis and re-clamp", () => {
  const want = {
    "3axis": ["top", "a", false],
    6: ["6", "a", false],
    "3+2": ["3+2", "a", false],
    "4axis-a": ["4axis", "a", false],
    "4axis-a-reclamp": ["4axis", "a", true],
    "4axis-b": ["4axis", "b", false],
    "4axis-b-reclamp": ["4axis", "b", true],
  };
  assert.deepEqual(Object.keys(MACHINES).sort(), Object.keys(want).sort());
  const page = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  for (const [machine, [directions, rotary, reclamp]] of Object.entries(want)) {
    const s = pageSettings({ ...TITANIUM, machine });
    assert.deepEqual([s.directions, s.rotary, s.reclamp], [directions, rotary, reclamp], machine);
    assert.match(page, new RegExp(`<option value="${directions.replace("+", "\\+")}"`), `the page offers ${directions}`);
  }
});

test("the material, finish, radius and stock are the page's values", () => {
  const page = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  const s = pageSettings(TITANIUM);
  assert.deepEqual(s, { directions: "4axis", rotary: "b", reclamp: true, material: "titanium-6al4v", finish: "0.8", radius: "6", stock: "90, 50, 25" });
  for (const ra of [6.3, 3.2, 1.6, 0.8, 0.4, 0.2]) {
    const f = pageSettings({ ...TITANIUM, finish_ra: ra }).finish;
    assert.match(page, new RegExp(`<option value="${f}"`), `the page's finish list has ${f}`);
  }
  assert.equal(pageSettings({ ...TITANIUM, finish_ra: 3.2 }).finish, "standard");
  assert.match(page, /<option value="titanium-6al4v"/);
  assert.equal(pageSettings({ ...TITANIUM, stock: null }).stock, "");
  assert.equal(pageSettings({ ...TITANIUM, tool_diameter: 3.175 }).radius, "1.5875");
});

test("the status sentence says what the settings now are and what to do", () => {
  assert.equal(
    intentNote(TITANIUM, "Titanium Ti-6Al-4V"),
    "Its machining intent is now in the settings below: Titanium Ti-6Al-4V, 4-axis, rotary B, re-clamped, Ra 0.8 µm, 12 mm smallest tool (radius 6 mm), stock 90 x 50 x 25 mm. Drop its STEP export to check it with them.",
  );
  assert.match(intentNote({ ...TITANIUM, stock: null }, "x"), /, no stock size\. /);
});
