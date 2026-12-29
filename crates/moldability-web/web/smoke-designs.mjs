// Headless-browser checks of SolidCraft designs on the moldability page (CamCraftLabs#430), run by
// smoke.mjs: the site's one design reader is fetched by the first design and not before; a dropped
// design gives the findings of expected.json; a broken design gets a plain error; a newer file takes
// the place of a design that is still read. Original code on the DevTools protocol.
// `drop(name, bytes)` drops a file on the page and gives what the page shows right after it;
// `until(test, what, ms)` waits for a status line;
// `expectPart(name, rules, ms)` waits for a part's result and compares it; `shown()` reads the page;
// `tip` is what the page adds after a design's result.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { sleep } from "../../machinability-web/web/chrome.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const design = (part) => readFile(join(ROOT, "tools/mold-parts/designs", `${part}.sc`));
const READER = `performance.getEntriesByType("resource").map((e) => new URL(e.name).pathname).filter((n) => n.includes("design-reader"))`;

// Returns one line for the smoke test's report.
export async function checkDesigns({ evaluate, drop, until, expectPart, shown, expected, tip }) {
  assert.deepEqual(await evaluate(READER), [], "STEP files, STL files and the examples fetch nothing of the design reader");
  assert.equal(await evaluate(`document.getElementById("file").getAttribute("accept")`), ".step,.stp,.stl,.sc,.solidcraft");

  // The first design waits for the engine (fetched once).
  for (const [part, end] of [["boss", "sc"], ["undercut", "solidcraft"], ["clean", "sc"]]) {
    const name = `${part}.${end}`;
    const during = await drop(name, await design(part));
    assert.deepEqual([during.cards, during.shown], [0, false], `${name}: the old result is cleared at once`);
    const r = await expectPart(name, expected[part].rules, 240_000);
    assert.ok(r.status.endsWith(tip), `the plugin is a tip after the result: ${r.status}`);
  }
  const files = await evaluate(READER);
  assert.ok(files.length > 0, "the first design fetched the reader");
  for (const f of files) assert.match(f, /\/machinability\/design-reader\//, "the machinability page's reader, not a second one");

  const whole = await design("clean");
  for (const [name, bytes, why] of [
    ["broken.sc", "not a design", /this is not a SolidCraft design/],
    ["cut.sc", whole.subarray(0, whole.length >> 1), /SolidCraft cannot open the design/],
  ]) {
    await drop(name, bytes);
    const s = await until((x) => x.startsWith(`Cannot read the design ${name}: `) || x.startsWith(`${name}: `), name);
    assert.match(s, why);
    const r = await shown();
    assert.deepEqual([r.cards, r.shown, r.file], [0, false, ""], `${name}: no result`);
  }

  // A STEP file dropped while a design is read: its result stays, the design's never shows.
  await drop("wall.sc", await design("wall"));
  await drop("rib.step", await readFile(join(ROOT, "data/mold/parts/rib.step")));
  await expectPart("rib.step", expected.rib.rules);
  await sleep(3000);
  assert.match((await shown()).status, /^rib\.step: /, "the design that was replaced shows nothing");
  return "designs dropped: boss.sc, undercut.solidcraft and clean.sc give the findings of expected.json; a broken design gets a plain error; a newer file takes the place of a design";
}
