// Tests of intent.js (CamCraftLabs#396): the machining intent that the SolidCraft plugin keeps in a
// design (the format of CamCraftLabs#395, docs/schemas/machinability-plugin/intent.schema.json),
// read from a dropped .sc into the page's settings. Original code; Node 22 or later
// (DecompressionStream "deflate-raw"), no packages. The drop itself is checked in headless Chrome
// (smoke-designs.mjs).
// Usage: node --test crates/machinability-web/web/intent.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { DATA_PATH, FIELDS, MACHINES, applyIntent, checkIntent, intentNote, pageSettings, readIntent, zipEntry } from "./intent.js";
import { addEntries, makeZip } from "./zip-make.mjs";

const TITANIUM = { material: "titanium-6al4v", machine: "4axis-b", finish_ra: 0.8, tool_min_diameter: 12, stock: [90, 50, 25] };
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
  // Each field is optional: the intent has only the fields the design keeps.
  const { stock, finish_ra, ...some } = TITANIUM;
  assert.deepEqual(await readIntent(design({ intent: some })), { intent: some });
  // The fields are the plugin's.
  const rust = readFileSync(new URL("../../machinability-plugin/src/intent.rs", import.meta.url), "utf8");
  for (const f of FIELDS) assert.match(rust, new RegExp(`"${f}",`), f);
});

test("a design without an intent, or a file that is no container, leaves the settings alone", async () => {
  assert.deepEqual(await readIntent(design({ requirement: "score>=70" })), { intent: null });
  // An empty intent is none, as in the plugin.
  assert.deepEqual(await readIntent(design({ intent: {} })), { intent: null });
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
  // The same design with the plugin's data added (zip-make.mjs), as smoke-designs.mjs drops it.
  const kept = addEntries(bytes, [{ name: DATA_PATH, data: JSON.stringify({ intent: TITANIUM }), deflate: true }]);
  assert.deepEqual(await readIntent(kept), { intent: TITANIUM });
  assert.deepEqual(zipEntry(kept, "document.json"), doc, "its own entries are the same");
});

// CamCraftLabs#430: what a dropped design does to the settings, with stand-ins for the controls.
test("only the settings that the intent sets change, and a name the page does not list is said", () => {
  const control = (value, listed) => {
    let v = value;
    return {
      get value() { return v; },
      set value(x) { v = !listed || listed.includes(x) ? x : ""; }, // as a <select> does
      checked: true,
      dispatchEvent() {},
      get selectedOptions() { return [{ defaultSelected: true, textContent: `${v} name (default)` }]; },
    };
  };
  const page = () => {
    const ids = { directions: control("top"), rotary: control("a"), reclamp: control(""), "material-find": control("x"), material: control("aluminum-6061", ["aluminum-6061", "peek"]), finish: control("standard", ["standard", "0.8"]), radius: control("3"), stock: control("") };
    return { ids, $: (id) => ids[id] };
  };
  const a = page();
  assert.equal(applyIntent({ intent: null }, a.$, assert.fail)(), "");
  assert.match(applyIntent({ intent: null, error: "x" }, a.$, assert.fail)(), /does not read \(x\); the settings are as they were\.$/);
  assert.equal(a.ids.directions.value, "top");
  let rotary = 0;
  const note = applyIntent({ intent: { material: "peek", machine: "4axis-b" } }, a.$, () => (rotary += 1));
  assert.equal(note(), "It was checked with its machining intent, now in the settings above: peek name, 4-axis indexer around Y (B axis).");
  assert.deepEqual([a.ids.directions.value, a.ids.rotary.value, a.ids.reclamp.checked, a.ids.radius.value, rotary], ["4axis", "b", false, "3", 1]);
  const b = page();
  assert.match(applyIntent({ intent: { material: "unobtainium" } }, b.$, assert.fail)(), /\(this page has no material "unobtainium", so it stays as it was\)$/);
  assert.equal(b.ids.material.value, "aluminum-6061");
});

test("an intent that does not read says why and changes nothing", async () => {
  for (const [bad, why] of [
    [{ ...TITANIUM, machine: "5axis" }, 'machine "5axis" is not one of'],
    [{ ...TITANIUM, machine: "4axis-b-reclamp" }, "is not one of"],
    [{ ...TITANIUM, tool_min_diameter: 0 }, "smallest tool"],
    [{ ...TITANIUM, finish_ra: "fine" }, "finish"],
    [{ ...TITANIUM, stock: [10, 20] }, "stock"],
    [{ ...TITANIUM, material: "" }, "material"],
    [{ ...TITANIUM, tool_diameter: 12 }, '"tool_diameter" is not an intent field'],
    ["3axis", "not an object"],
  ]) {
    const r = await readIntent(design({ intent: bad }));
    assert.equal(r.intent, null, JSON.stringify(bad));
    assert.ok(r.error.includes(why), `${JSON.stringify(bad)}: ${r.error}`);
  }
  const broken = makeZip([{ name: DATA_PATH, data: "{not json", deflate: false }]);
  assert.match((await readIntent(broken)).error, /not JSON/);
  assert.equal(checkIntent(TITANIUM).intent.machine, "4axis-b");
});

test("each machine becomes the page's tool directions and rotary axis", () => {
  const want = {
    "3axis": ["top", undefined],
    6: ["6", undefined],
    "3+2": ["3+2", undefined],
    "4axis": ["4axis", "a"],
    "4axis-b": ["4axis", "b"],
  };
  assert.deepEqual(Object.keys(MACHINES).sort(), Object.keys(want).sort());
  const page = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  for (const [machine, [directions, rotary]] of Object.entries(want)) {
    const s = pageSettings({ machine });
    assert.deepEqual([s.directions, s.rotary], [directions, rotary], machine);
    if (rotary) assert.equal(s.reclamp, false, machine);
    assert.match(page, new RegExp(`<option value="${directions.replace("+", "\\+")}"`), `the page offers ${directions}`);
  }
});

test("the material, finish, radius and stock are the page's values", () => {
  const page = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  const s = pageSettings(TITANIUM);
  assert.deepEqual(s, { directions: "4axis", rotary: "b", reclamp: false, material: "titanium-6al4v", finish: "0.8", radius: "6", stock: "90, 50, 25" });
  for (const ra of [6.3, 3.2, 1.6, 0.8, 0.4, 0.2]) {
    const f = pageSettings({ finish_ra: ra }).finish;
    assert.match(page, new RegExp(`<option value="${f}"`), `the page's finish list has ${f}`);
  }
  assert.equal(pageSettings({ finish_ra: 3.2 }).finish, "standard");
  assert.match(page, /<option value="titanium-6al4v"/);
  assert.equal(pageSettings({ tool_min_diameter: 3.175 }).radius, "1.5875");
  // A field the design leaves out changes no control.
  assert.deepEqual(pageSettings({ tool_min_diameter: 4 }), { radius: "2" });
});

test("the status sentence says what the settings now are", () => {
  assert.equal(
    intentNote(TITANIUM, "Titanium Ti-6Al-4V"),
    "It was checked with its machining intent, now in the settings above: Titanium Ti-6Al-4V, 4-axis indexer around Y (B axis), Ra 0.8 µm, 12 mm smallest tool (radius 6 mm), stock 90 x 50 x 25 mm.",
  );
  assert.equal(
    intentNote({ tool_min_diameter: 2 }, "x"),
    "It was checked with its machining intent, now in the settings above: 2 mm smallest tool (radius 1 mm).",
  );
});

test("a hardened intent ticks the page's box and says so (CamCraftLabs#617)", () => {
  const i = { material: "tool-steel-o1", hardened: true };
  assert.deepEqual(checkIntent(i), { intent: i });
  assert.equal(pageSettings(i).hardened, true);
  assert.equal(pageSettings({ hardened: false }).hardened, false);
  assert.equal(intentNote(i, "Tool steel O1"), "It was checked with its machining intent, now in the settings above: Tool steel O1, hardened after machining.");
  assert.match(checkIntent({ hardened: "yes" }).error, /hardened is not true or false/);
});

test("an intent with something square sets the page's choice and says so (CamCraftLabs#1285)", () => {
  const i = { material: "aluminum-6061", square_fit: true };
  assert.deepEqual(checkIntent(i), { intent: i });
  assert.equal(pageSettings(i).squareFit, "yes");
  assert.equal(pageSettings({ square_fit: false }).squareFit, "no");
  const page = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  for (const value of ["yes", "no"]) assert.match(page, new RegExp(`<option value="${value}"`));
  assert.equal(intentNote(i, "Aluminium 6061"), "It was checked with its machining intent, now in the settings above: Aluminium 6061, something square goes into its pockets.");
  assert.match(checkIntent({ square_fit: "yes" }).error, /square_fit is not true or false/);
});
