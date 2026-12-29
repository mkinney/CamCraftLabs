// Headless-browser checks of SolidCraft designs on the page (CamCraftLabs#430), run by smoke.mjs: the
// design reader is fetched by the first design and not before; a dropped design is made into STEP in
// the page and gives the findings of expected.json; its machining intent goes into the settings; a
// broken design gets a plain error; a newer file takes the place of a design that is still read.
// Original code on the DevTools protocol.
// `evaluate(expression)` runs in the page; `dropInPage` is the page function that drops a file
// (selector, name, base64); `until(test, what, ms)` waits for a status line; `shown()` reads the
// result and `shownInPage` is its page expression; `rulesOf(part)` gives the rule of each place in
// expected.json (the six sides).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep } from "./chrome.mjs";
import { INTENT_SET, PLUGIN_TIP } from "./design-file.js";
import { DATA_PATH } from "./intent.js";
import { dropAndRead } from "./smoke-drop.mjs";
import { expectFileName } from "./smoke-key.mjs";
import { addEntries } from "./zip-make.mjs";

const DESIGNS = resolve(dirname(fileURLToPath(import.meta.url)), "../../../tools/solidcraft-parts/designs");
export const readDesign = (part) => readFile(join(DESIGNS, `${part}.sc`));

// The settings controls of the page, as an intent sets them (intent.js pageSettings).
const SETTINGS = `(() => {
  const v = (id) => document.getElementById(id);
  return { directions: v("directions").value, rotary: v("rotary").value, reclamp: v("reclamp").checked,
    rotaryShown: !v("rotary-settings").hidden, material: v("material").value, finish: v("finish").value,
    radius: v("radius").value, stock: v("stock").value };
})()`;

// Puts the settings back as `s` (SETTINGS), so the checks after this one run with the defaults.
const restore = (s) => `(() => {
  const s = ${JSON.stringify(s)}, v = (id) => document.getElementById(id);
  for (const k of ["directions", "rotary", "material", "finish", "radius", "stock"]) v(k).value = s[k];
  v("reclamp").checked = s.reclamp;
  v("directions").dispatchEvent(new Event("change"));
})()`;

const READER = `performance.getEntriesByType("resource").map((e) => e.name).filter((n) => n.includes("design-reader"))`;

// Returns one line for the smoke test's report.
export async function checkDesigns({ evaluate, dropInPage, until, shown, shownInPage, rulesOf, partB64 }) {
  const dropB64 = (selector, name, b64) => evaluate(`(${dropInPage})(${JSON.stringify(selector)}, ${JSON.stringify(name)}, ${JSON.stringify(b64)})`);
  const drop = (selector, name, bytes) => dropB64(selector, name, Buffer.from(bytes).toString("base64"));
  const ended = (name) => (x) => x.startsWith(`${name}: `) || x.startsWith("Cannot ");
  const out = [];
  const before = await evaluate(SETTINGS);
  assert.deepEqual(await evaluate(READER), [], "STEP files and the examples fetch nothing of the design reader");
  assert.equal(await evaluate(`document.getElementById("file").getAttribute("accept")`), ".step,.stp,.sc,.solidcraft");

  // The six sides, as in expected.json. The first design waits for the engine (fetched once).
  await evaluate(restore({ ...before, directions: "6" }));
  for (const [selector, part, end] of [["body", "sharp_corner", "sc"], ["#drop", "three_setups", "solidcraft"]]) {
    const name = `${part}.${end}`;
    const b64 = (await readDesign(part)).toString("base64");
    const { drop: step, after: during } = await evaluate(`(${dropAndRead(shownInPage)})(${JSON.stringify(selector)}, ${JSON.stringify(name)}, ${JSON.stringify(b64)})`);
    assert.equal(step.dropTaken, true, `the drop of ${name} is taken, not opened by the browser`);
    assert.deepEqual([during.rules, during.scoreShown, during.again], [[], false, false], `${name}: the old result is cleared at once`);
    const s = await until(ended(name), `drop of ${name}`, 240_000);
    const want = rulesOf(part);
    assert.match(s, new RegExp(`^${name.replace(".", "\\.")}: \\d+ problems? in ${want.length} places? `), `drop of ${name}`);
    assert.ok(s.endsWith(PLUGIN_TIP), `the plugin is a tip after the result: ${s}`);
    const r = await shown();
    assert.deepEqual(r.rules, want, `${name}: the findings of expected.json`);
    assert.ok(r.scoreShown && r.again, `${name}: score shown, "check again" on`);
    await expectFileName(evaluate, name, `drop of ${name}`);
    out.push(`${name}: ${want.length} findings as expected.json`);
  }
  assert.ok((await evaluate(READER)).length > 0, "the first design fetched the reader");

  // A fix on a design gives a STEP file.
  await drop("body", "sharp_corner.sc", await readDesign("sharp_corner"));
  await until(ended("sharp_corner.sc"), "the design with sharp corners again");
  await evaluate(`document.getElementById("fix-all").click()`);
  const fixed = await until((x) => x.startsWith("sharp_corner-fixed.step: ") || x.startsWith("Cannot "), "Apply fix on a design");
  assert.match(fixed, /^sharp_corner-fixed\.step: 4 corners rounded /);
  await evaluate(restore(before));

  // Broken designs: a plain error, the old result cleared, and the next design is read.
  const whole = await readDesign("clean");
  for (const [name, bytes, why] of [
    ["broken.sc", Buffer.from("not a design"), /this is not a SolidCraft design/],
    ["cut.sc", whole.subarray(0, whole.length >> 1), /SolidCraft cannot open the design/],
  ]) {
    await drop("body", name, bytes);
    const s = await until((x) => x.startsWith(`Cannot read the design ${name}: `), name);
    assert.match(s, why);
    const r = await shown();
    assert.deepEqual([r.rules, r.scoreShown, r.again], [[], false, false], `${name}: no result`);
  }
  out.push("broken designs: a plain error");

  // A STEP file dropped while a design is read: its result stays, the design's never shows.
  await drop("body", "slot_plate.sc", await readDesign("slot_plate"));
  await dropB64("body", "thin_wall.step", await partB64("thin_wall"));
  await until(ended("thin_wall.step"), "a STEP file after a design");
  await sleep(3000);
  assert.match((await shown()).status, /^thin_wall\.step: /, "the design that was replaced shows nothing");
  out.push("a newer file takes the place of a design");

  out.push(await checkIntent({ evaluate, drop, until, ended, before }));
  return `designs dropped: ${out.join("; ")}`;
}

// CamCraftLabs#396: a design that keeps a machining intent is checked with it, and the status says so.
async function checkIntent({ evaluate, drop, until, ended, before }) {
  // Re-clamp on first: the plugin's 4-axis machines turn without re-clamping, so the drop clears it.
  await evaluate(`document.getElementById("reclamp").checked = true`);
  const intent = { material: "titanium-6al4v", machine: "4axis-b", finish_ra: 0.8, tool_min_diameter: 12, stock: [900, 500, 250] };
  const design = addEntries(await readDesign("clean"), [
    { name: "plugins/machinability/meta.json", data: '{"plugin":"machinability","format":1}', deflate: true },
    { name: DATA_PATH, data: JSON.stringify({ intent }), deflate: true },
  ]);
  await drop("body", "bracket.sc", design);
  const s = await until(ended("bracket.sc"), "a design with a machining intent");
  assert.ok(s.startsWith("bracket.sc: "), s);
  assert.ok(s.includes(" It was checked with its machining intent, now in the settings above: Titanium"), s);
  assert.ok(s.endsWith(PLUGIN_TIP), s);
  assert.deepEqual(
    await evaluate(SETTINGS),
    { directions: "4axis", rotary: "b", reclamp: false, rotaryShown: true, material: "titanium-6al4v", finish: "0.8", radius: "6", stock: "900, 500, 250" },
    "the page's settings are the design's intent",
  );
  // The check ran with them: the finer finish is a finding of the part that has none by default.
  const rules = await evaluate(`[...document.querySelectorAll("#findings .rule")].map((x) => x.textContent)`);
  assert.ok(rules.includes("MACH-FINISH"), `checked with the intent: ${rules}`);
  // The check cannot run (a travel that is no travel): the settings have changed, and the page says so.
  await evaluate(restore(before));
  await evaluate(`document.getElementById("travel").value = "x"`);
  await drop("body", "bracket.sc", design);
  const no = await until((x) => x.startsWith("Machine travel: ") || ended("bracket.sc")(x), "an intent with a wrong travel");
  assert.equal(no, `Machine travel: give three numbers X, Y, Z in mm. ${INTENT_SET}`);
  assert.equal((await evaluate(SETTINGS)).material, "titanium-6al4v", "the settings are the intent's");
  await evaluate(`document.getElementById("travel").value = ""`);
  await evaluate(restore(before));
  assert.deepEqual(await evaluate(SETTINGS), before, "the settings are back for the next checks");
  return "a design with a machining intent is checked with it (4-axis B, titanium, Ra 0.8, R6, stock)";
}
