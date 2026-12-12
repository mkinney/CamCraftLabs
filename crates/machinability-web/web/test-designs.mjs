// Tests of the SolidCraft design reader in the built page (CamCraftLabs#255, CamCraftLabs#430), in
// Node: every test design goes through the engine's own parts and the page's STEP reader, and gives the
// findings of its STEP export and of the command-line tool. Node 22 or later, no packages.
// Usage: node crates/machinability-web/web/test-designs.mjs <build-dir> <machinability-cli>

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

const [buildArg, cliArg] = process.argv.slice(2);
assert.ok(buildArg && cliArg, "usage: node test-designs.mjs <build-dir> <machinability-cli>");
const dir = resolve(buildArg);
const cli = resolve(cliArg);
const sc = join(dir, "design-reader");
const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const DESIGNS = join(root, "tools/solidcraft-parts/designs");
const STORED = join(root, "data/machinability/solidcraft");
const EXPECTED = JSON.parse(await readFile(join(root, "data/machinability/expected.json"), "utf8")).parts;
const namesIn = async (d) => (await readdir(d)).filter((f) => f.endsWith(".sc")).map((f) => f.slice(0, -3)).sort();

const { load } = await import(pathToFileURL(join(dir, "glue.js")).href);
const reader = await load(await readFile(join(dir, "machinability_web.wasm")));
const { loadEngine } = await import(pathToFileURL(join(sc, "engine.js")).href);
const asked = [];
const get = async (url) => {
  asked.push(url.pathname.split("/").at(-1));
  return new Response(await readFile(url));
};
const engine = await loadEngine({ get });

// As in test.mjs: what must be the same.
function summary(a, setups) {
  const by = {};
  for (const f of a.report.findings) by[`${f.rule_id} ${f.severity}`] = (by[`${f.rule_id} ${f.severity}`] ?? 0) + 1;
  return {
    rules: Object.fromEntries(Object.entries(by).sort()),
    ...(setups ? { setups: a.setups, directions: a.setup_directions } : {}),
    score: Math.round(a.score * 10) / 10,
    verdict: a.verdict,
    marks: a.marks.map((m) => [m.rule_id, m.faces, m.group]),
  };
}

// The coarse stored mesh of loft_overhang adds a left setup in the CLI (CamCraftLabs#336, as in
// test.mjs and crates/machinability-sc/tests/designs.rs); its findings are the same.
const PLAN_BY_MESH = new Set(["loft_overhang"]);

const DESIGN_NAMES = await namesIn(DESIGNS);
test("the test designs are in the folder", () => assert.ok(DESIGN_NAMES.length >= 17, DESIGN_NAMES.join(" ")));

for (const name of DESIGN_NAMES) {
  test(`${name}.sc gives the findings of its STEP export, of the command-line tool and of expected.json`, async () => {
    const made = engine.toStep(new Uint8Array(await readFile(join(DESIGNS, `${name}.sc`))));
    assert.equal(made.ok, true, made.error);
    const options = { directions: "6" }; // the six sides of expected.json
    const r = await reader.analyze(`${name}.sc`, made.step, options);
    assert.equal(r.ok, true, r.error);
    const step = await reader.analyze(`${name}.step`, await readFile(join(STORED, `${name}.step`)), options);
    assert.equal(step.ok, true, step.error);
    assert.deepEqual(summary(r.analysis, true), summary(step.analysis, true), "the design and its STEP export");
    const out = execFileSync(cli, ["analyze", join(STORED, `${name}.brep.json`), "--format", "json", "--directions", "6"], { encoding: "utf8" });
    const plan = !PLAN_BY_MESH.has(name);
    assert.deepEqual(summary(r.analysis, plan), summary(JSON.parse(out), plan), "the page and the CLI");
    const got = {};
    for (const f of r.analysis.report.findings) got[f.rule_id] = (got[f.rule_id] ?? 0) + 1;
    assert.deepEqual(got, EXPECTED[name].rules, "expected.json");
    const [lo, hi] = EXPECTED[name].score;
    assert.ok(r.analysis.score >= lo && r.analysis.score <= hi, `score ${r.analysis.score}`);
  });
}

// The moldability page (CamCraftLabs#428) uses the same reader: each mold test design gives the shape
// of its stored STEP export.
test("the mold test designs give the shape of their STEP export", async () => {
  const designs = join(root, "tools/mold-parts/designs");
  const names = await namesIn(designs);
  assert.ok(names.length >= 9, names.join(" "));
  for (const name of names) {
    const made = engine.toStep(new Uint8Array(await readFile(join(designs, `${name}.sc`))));
    assert.equal(made.ok, true, `${name}: ${made.error}`);
    const [a, b] = [await reader.analyze("a.step", made.step), await reader.analyze("b.step", await readFile(join(root, "data/mold/solidcraft", `${name}.step`)))];
    assert.ok(a.ok && b.ok, `${name}: ${a.error ?? b.error}`);
    assert.deepEqual([a.reader.kinds, a.reader.edges], [b.reader.kinds, b.reader.edges], name);
    a.analysis.bbox_size.forEach((x, i) => assert.ok(Math.abs(x - b.analysis.bbox_size[i]) < 1e-6, `${name}: size ${a.analysis.bbox_size}`));
  }
});

test("a broken design gets a plain error, and the engine reads the next one", async () => {
  const whole = new Uint8Array(await readFile(join(DESIGNS, "clean.sc")));
  for (const [what, bytes] of [
    ["empty", new Uint8Array()],
    ["a STEP file", new TextEncoder().encode("ISO-10303-21;")],
    ["a zip that is no design", new TextEncoder().encode("PK\u0003\u0004garbage")],
    ["cut off", whole.subarray(0, whole.length >> 1)],
  ]) {
    const r = engine.toStep(bytes);
    assert.equal(r.ok, false, what);
    assert.match(r.error, /SolidCraft/, what);
    assert.equal(r.restart, undefined, `${what}: the engine goes on`);
  }
  assert.equal(engine.toStep(whole).ok, true);
});

// Cloudflare Pages takes no file over 25 MiB (scripts/site/pages.py).
test("the engine comes in parts that the site can serve, each asked for once", async () => {
  const bins = (await readdir(sc)).filter((f) => f.endsWith(".bin")).sort();
  assert.deepEqual(asked, bins);
  for (const f of await readdir(sc)) assert.ok((await stat(join(sc, f))).size <= 25 * 1024 * 1024, f);
});

// The design stays on this computer: the engine imports only the clock, random numbers, JavaScript's
// global object and wasm-bindgen's own helpers (names without their hash), and its scripts ask only
// for the files of their folder.
test("the design reader has nothing that could send the design anywhere", async () => {
  const { joined } = await import(pathToFileURL(join(sc, "join.js")).href);
  const { BYTES, PARTS } = await import(pathToFileURL(join(sc, "parts.js")).href);
  const wasm = await new Response(joined(PARTS, BYTES, get).pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
  const imports = WebAssembly.Module.imports(await WebAssembly.compile(wasm)).map((i) => `${i.kind} ${i.name.replace(/_[0-9a-f]{16}$/, "")}`);
  assert.deepEqual([...new Set(imports)].sort(), [
    "function __wbg___wbindgen_is_undefined",
    "function __wbg___wbindgen_throw",
    "function __wbg_getRandomValues",
    "function __wbg_now",
    "function __wbg_performance",
    "function __wbg_static_accessor_GLOBAL",
    "function __wbg_static_accessor_GLOBAL_THIS",
    "function __wbg_static_accessor_SELF",
    "function __wbg_static_accessor_WINDOW",
    "function __wbindgen_generic",
    "function __wbindgen_init_externref_table",
  ]);
  const scripts = (await readdir(sc)).filter((f) => f.endsWith(".js")).sort();
  assert.deepEqual(scripts, ["design-worker.js", "design.js", "engine.js", "join.js", "machinability_sc.js", "parts.js"]);
  const fetches = {};
  for (const f of scripts) {
    const js = await readFile(join(sc, f), "utf8");
    assert.doesNotMatch(js, /https?:\/\/|XMLHttpRequest|sendBeacon|WebSocket|EventSource|importScripts|import\((?!\))|eval\(|new Function/, f);
    const n = [...js.matchAll(/\bfetch\(/g)].length;
    if (n) fetches[f] = n;
  }
  // engine.js fetches the parts of parts.js; the glue would fetch its module by a name (never given).
  assert.deepEqual(fetches, { "engine.js": 1, "machinability_sc.js": 1 });
});
