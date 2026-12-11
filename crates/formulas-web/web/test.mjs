// Tests of the built page (CamCraftLabs#88): the WebAssembly module through the same glue the
// page uses, and the page's promises (no upload, no tracking, no suggested cutting value).
// Node 20 or later, no packages. The input values are arbitrary test numbers, not cutting advice.
// Usage: node crates/formulas-web/web/test.mjs <build-dir>   (see crates/formulas-web/build.sh)

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const arg = process.argv[2];
assert.ok(arg, "usage: node test.mjs <build-dir>");
const dir = resolve(arg);
const { load } = await import(pathToFileURL(join(dir, "glue.js")).href);
const m = await load(await readFile(join(dir, "formulas_web.wasm")));
const close = (a, b) => assert.ok(Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b)), `${a} != ${b}`);

test("the module lists every calculator with relation, range, source and page", () => {
  const list = m.calculators();
  assert.deepEqual(list.map((c) => c.id), [
    "scallop-height", "scallop-stepover", "engagement-angle", "width-for-angle",
    "mean-chip-thickness", "chord-sagitta", "chord-length", "spindle-speed-feed",
  ]);
  for (const c of list) {
    for (const k of ["relation", "valid", "source", "page"]) assert.ok(c[k], `${c.id} ${k}`);
    assert.ok(c.inputs.length > 0 && c.outputs.length > 0, c.id);
  }
});

test("the WebAssembly build gives the identities of the formula records", () => {
  close(m.compute("scallop-height", { R: 3, s: 6 }).results[0].value, 3);
  close(m.compute("engagement-angle", { ae: 5, D: 10 }).results[0].value, 90);
  close(m.compute("width-for-angle", { phi_deg: 180, D: 10 }).results[0].value, 10);
  close(m.compute("mean-chip-thickness", { fz: 0.1, ae: 8, D: 8 }).results[1].value, 0.2 / Math.PI);
  const [n, vf] = m.compute("spindle-speed-feed", { Vc: 1, D: 2, fz: 0.5, z: 3 }).results.map((r) => r.value);
  close((n * Math.PI * 2) / 1000, 1);
  close(vf, 0.5 * 3 * n);
});

test("wrong input gives an error, not a number", () => {
  assert.equal(m.compute("scallop-height", { R: 3 }).ok, false);
  assert.equal(m.compute("scallop-height", { R: 3, s: 7 }).ok, false);
  assert.equal(m.compute("nope", {}).ok, false);
  // NaN and Infinity become null in JSON: refused as "not a number".
  assert.equal(m.compute("scallop-height", { R: NaN, s: 1 }).ok, false);
  assert.equal(m.compute("scallop-height", { R: "3 (Größe ✓)", s: 1 }).ok, false);
});

test("inch entry gives the same cut as millimetres", () => {
  const mm = m.compute("spindle-speed-feed", { Vc: 30.48, D: 12.7, fz: 0.0508, z: 2 }).results;
  const inch = m.compute("spindle-speed-feed", { units: "inch", Vc: 100, D: 0.5, fz: 0.002, z: 2 }).results;
  close(inch[0].value, mm[0].value);
  close(inch[1].value * 25.4, mm[1].value);
  assert.equal(inch[1].unit, "in/min");
  assert.equal(m.compute("scallop-height", { units: "furlong", R: 5, s: 6 }).ok, false);
  assert.equal(m.calculators()[0].inputs[0].unit_inch, "in");
});

test("many calls in a row stay correct", () => {
  for (let i = 1; i < 2000; i++) {
    close(m.compute("scallop-height", { R: i, s: 2 * i }).results[0].value, i);
  }
});

test("the page makes no request except to its own files", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  const stripped = html.replace(/<!--[\s\S]*?-->/g, "");
  const metas = [...stripped.matchAll(/<meta\s+http-equiv="Content-Security-Policy"\s+content="([^"]*)"\s*>/gi)];
  assert.equal(metas.length, 1, "one CSP meta tag");
  assert.equal(
    metas[0][1],
    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'",
  );
  for (const t of stripped.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(t[0], /(https?:)?\/\//i, t[0]);
  }
  for (const name of ["app.js", "glue.js"]) {
    const js = await readFile(join(dir, name), "utf8");
    assert.doesNotMatch(
      js,
      /XMLHttpRequest|sendBeacon|WebSocket|EventSource|new Image|importScripts|import\(|innerHTML|insertAdjacentHTML|document\.write|eval\(|new Function|navigator\[|window\.open|\.assign\(|location\.(href\s*=|replace\()|location\s*=[^=]|\.src\s*=|\.href\s*=/,
      name,
    );
    // In the site build the file name carries its content hash (CamCraftLabs#329, scripts/site/versions.py).
    for (const f of js.matchAll(/fetch\(([^)]*)\)/g)) {
      assert.match(f[1], /^\s*"[A-Za-z0-9_.-]+(\?v=[0-9a-f]{12})?"\s*$/, `${name}: fetch of a relative file only: ${f[0]}`);
    }
    assert.doesNotMatch(js, /https?:\/\//, `${name}: no external URL`);
  }
});

test("the page suggests no value and carries its notices", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  const app = await readFile(join(dir, "app.js"), "utf8");
  // No default, placeholder or example value for any input.
  assert.doesNotMatch(app, /input\.(value|placeholder|defaultValue)\s*=\s*[^=]/);
  assert.doesNotMatch(html, /<input\b/);
  assert.match(html, /A formula is not a cutting recommendation/);
  assert.match(html, /Nothing comes from the code, posts or output of other CAM software/);
  assert.match(html, /Your numbers stay on your computer/);
});
