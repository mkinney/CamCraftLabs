// Headless-browser checks of SolidCraft designs on the page (CamCraftLabs#255), run by smoke.mjs:
// a design dropped as it is gets fetched through the design reader, made into STEP with SolidCraft's
// engine and checked; `.solidcraft` reads as `.sc`; a file named `.sc` that is not a design gets
// SolidCraft's error. Original code on the DevTools protocol.
// `evaluate(expression)` runs in the page; `until(test, what, ms)` waits for a status line; `shown()` reads the result; `rulesOf(part)` gives
// the rule of each place in expected.json (the six sides).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const DESIGNS = resolve(dirname(fileURLToPath(import.meta.url)), "../../../tools/solidcraft-parts/designs");

const setDirections = (evaluate, value) =>
  evaluate(`(() => { const d = document.getElementById("directions"); d.value = ${JSON.stringify(value)}; d.dispatchEvent(new Event("change")); return d.value; })()`);

// Returns one line for the smoke test's report. `dropInPage` is smoke.mjs's page function that drops
// a file (selector, name, base64) and reports what the page took.
export async function checkDesigns({ evaluate, dropInPage, until, shown, rulesOf }) {
  const drop = (selector, name, bytes) =>
    evaluate(`(${dropInPage})(${JSON.stringify(selector)}, ${JSON.stringify(name)}, ${JSON.stringify(Buffer.from(bytes).toString("base64"))})`);
  const out = [];
  for (const part of ["sharp_corner", "three_setups"]) {
    const name = `${part}.sc`;
    const step = await drop("body", name, await readFile(join(DESIGNS, name)));
    assert.equal(step.dropTaken, true, `the drop of ${name} is taken`);
    // The first design waits for the module (fetched once).
    const s = await until((x) => x.startsWith(`${name}: `) || x.startsWith("Cannot "), `drop of ${name}`, 240_000);
    // expected.json is for the six sides; the page is on the top only here, so the count is the
    // CLI's for the top only (test.mjs compares every design with the CLI).
    assert.match(s, new RegExp(`^${part}\\.sc: (no findings|\\d+ problems? in \\d+ places?) `), `drop of ${name}`);
    const r = await shown();
    assert.ok(r.scoreShown && r.again, `${name}: score shown, "check again" on`);
    out.push(`${name}: ${s.split(" (")[0].slice(name.length + 2)} (six sides: ${rulesOf(part).length})`);
  }
  // The same design under the other extension, on the drop box, with the six sides of expected.json:
  // exactly its findings.
  assert.equal(await setDirections(evaluate, "6"), "6");
  const six = "three_setups.solidcraft";
  await drop("#drop", six, await readFile(join(DESIGNS, "three_setups.sc")));
  await until((x) => x.startsWith(`${six}: `) || x.startsWith("Cannot "), `drop of ${six}`);
  const r = await shown();
  assert.deepEqual(r.rules, rulesOf("three_setups"), `${six}: the findings of expected.json`);
  out.push(`${six} with the six sides: ${r.rules.length} findings as expected.json`);
  // The demo part of CamCraftLabs#267: the page's second example button loads the bundled design
  // and gives the findings of expected.json (the six sides are still on).
  await evaluate(`document.getElementById("example-demo").click()`);
  const demo = await until((x) => x.startsWith("machinability_demo.sc: ") || x.startsWith("Cannot "), "the demo example button", 240_000);
  assert.match(demo, /^machinability_demo\.sc: (no findings|\d+ problems? in \d+ places?) /, "the demo example button");
  const rd = await shown();
  assert.ok(rd.scoreShown && rd.again, "machinability_demo.sc: score shown, \"check again\" on");
  assert.deepEqual(rd.rules, rulesOf("machinability_demo"), "machinability_demo.sc: the findings of expected.json");
  out.push(`the demo example button: ${demo.split(" (")[0].slice("machinability_demo.sc: ".length)}`);
  assert.equal(await setDirections(evaluate, "top"), "top");
  // A file named .sc that is not a design gets SolidCraft's error and clears the result.
  await drop("body", "broken.sc", Buffer.from("not a design"));
  const broken = await until((x) => x.startsWith("Cannot read the design broken.sc: "), "a broken design");
  assert.match(broken, /not a SolidCraft design/);
  const after = await shown();
  assert.deepEqual([after.scoreShown, after.again], [false, false], "the old result is cleared");
  out.push("a broken .sc: message");
  return out.join("; ");
}
