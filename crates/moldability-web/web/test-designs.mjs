// Tests of SolidCraft designs on the moldability page (CamCraftLabs#430), in Node: every case of
// data/mold/expected.json, with its part as a design, goes through the site's design reader and this
// page's checker, and gives the findings of its STEP export, of the command-line tool and of
// expected.json. The reader itself is tested in crates/machinability-web/web/test-designs.mjs.
// Node 22 or later, no packages.
// Usage: node crates/moldability-web/web/test-designs.mjs <site-dir> <mold-cli>
//   <site-dir> has moldability/ (this page) and machinability/design-reader/ (build.sh).

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

const [siteArg, cliArg] = process.argv.slice(2);
assert.ok(siteArg && cliArg, "usage: node test-designs.mjs <site-dir> <mold-cli>");
const dir = join(resolve(siteArg), "moldability");
const cli = resolve(cliArg);
const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const DESIGNS = join(root, "tools/mold-parts/designs");
const STORED = join(root, "data/mold/solidcraft");
// A part whose SolidCraft files are not made yet (AWAITING_OUTPUT of crates/mold/tests/solidcraft.rs,
// which checks that such a part has none of them) has no design or export to test here.
const AWAITING = new Set(["hole_edge"]);
const CASES = Object.entries(JSON.parse(await readFile(join(root, "data/mold/expected.json"), "utf8")).parts)
  .filter(([name, want]) => !AWAITING.has(want.part ?? name));

const built = (path) => import(pathToFileURL(join(dir, path)).href);
const { open } = await built("glue.js");
const module = await open(await readFile(join(dir, "moldability_web.wasm")));

// The reader from the address that the page imports it from, so a wrong path fails here.
const page = await readFile(join(dir, "design-file.js"), "utf8");
const [, address] = page.match(/import\("([^"]+)design\.js"\)/);
const { loadEngine } = await built(`${address}engine.js`);
const engine = await loadEngine({ get: async (url) => new Response(await readFile(url)) });

const summary = (c) => c.report.findings.map((f) => `${f.rule_id} ${f.severity}`).sort();

test("every test part has its design", async () => {
  const names = (await readdir(DESIGNS)).filter((f) => f.endsWith(".sc")).map((f) => f.slice(0, -3));
  assert.deepEqual([...new Set(CASES.map(([name, want]) => want.part ?? name))].sort(), names.sort());
});

for (const [name, want] of CASES) {
  test(`${name}: the design gives the findings of its STEP export, of the command-line tool and of expected.json`, async () => {
    const part = want.part ?? name;
    const s = want.settings ?? {};
    const made = engine.toStep(new Uint8Array(await readFile(join(DESIGNS, `${part}.sc`))));
    assert.equal(made.ok, true, made.error);
    const r = await module.call("check", `${part}.sc`, s, made.step);
    assert.equal(r.ok, true, r.error);
    const step = await module.call("check", `${part}.step`, s, await readFile(join(STORED, `${part}.step`)));
    assert.equal(step.ok, true, step.error);
    assert.deepEqual(summary(r.check), summary(step.check), "the design and its STEP export");
    assert.deepEqual(r.check.marks.map((m) => m.faces), step.check.marks.map((m) => m.faces), "the marked faces");
    const flags = Object.entries({ process: "--process", material: "--material", texture_depth: "--texture", side_actions: "--side-action", pull: "--pull" }).flatMap(([k, flag]) => (s[k] === undefined ? [] : [flag, String(s[k])]));
    const line = JSON.parse(execFileSync(cli, ["check", join(STORED, `${part}.brep.json`), "--format", "json", ...flags], { encoding: "utf8" }));
    assert.deepEqual(summary(r.check), summary(line), "the page and the command-line tool");
    const got = {};
    for (const f of r.check.report.findings) got[f.rule_id] = (got[f.rule_id] ?? 0) + 1;
    assert.deepEqual(got, want.rules, "expected.json");
  });
}
