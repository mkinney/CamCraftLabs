// Tests of the built page (CamCraftLabs#27): the WebAssembly module through the same glue the
// page uses, and the page's promises (no upload, no tracking). Node 20 or later, no packages.
// Usage: node crates/nclint-web/web/test.mjs <build-dir>   (see crates/nclint-web/build.sh)

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const arg = process.argv[2];
assert.ok(arg, "usage: node test.mjs <build-dir>");
const dir = resolve(arg);
const { load } = await import(pathToFileURL(join(dir, "glue.js")).href);
const linter = await load(await readFile(join(dir, "nclint_web.wasm")));
const example = await readFile(join(dir, "example.nc"), "utf8");

test("the module lists all merged rule sets", () => {
  const ids = linter.controls().map((c) => c.id);
  for (const id of ["fanuc-0if-mc", "grbl", "haas-ngc-mill", "linuxcnc", "mach4", "tormach-pathpilot"]) {
    assert.ok(ids.includes(id), id);
  }
});

test("a seeded faulty program shows the expected findings with citations", () => {
  const r = linter.lint("fanuc-0if-mc", example);
  assert.equal(r.ok, true);
  const lines = new Set(r.findings.map((f) => f.line));
  assert.ok(lines.has(5), "X55 without a decimal point (line 5)");
  assert.ok(lines.has(6), "G73 without Q (line 6)");
  for (const f of r.findings) {
    assert.ok(f.doc && f.page > 0 && f.fact && f.fact_url.startsWith("https://"), f.rule);
  }
});

test("every control checks the program", () => {
  for (const c of linter.controls()) assert.equal(linter.lint(c.id, example).ok, true, c.id);
});

test("an unknown control, an empty program and non-ASCII text give a result", () => {
  assert.equal(linter.lint("nope", example).ok, false);
  assert.equal(linter.lint("grbl", "").ok, true);
  assert.equal(linter.lint("grbl", "(Größe ✓ 部品)\nG1 X1.\n").ok, true);
});

test("many calls in a row, with a large program, stay correct", () => {
  const big = "G1 X1. Y2. F100.\n".repeat(20000);
  for (let i = 0; i < 20; i++) assert.equal(linter.lint("haas-ngc-mill", big).ok, true);
  assert.equal(linter.lint("fanuc-0if-mc", example).findings.length > 0, true);
});

test("the page makes no request except to its own files", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  const app = await readFile(join(dir, "app.js"), "utf8");
  assert.match(html, /Content-Security-Policy/);
  assert.match(html, /default-src 'none'/);
  assert.match(html, /form-action 'none'/);
  // Only anchors may point outside; no script, link, img, iframe, form or style import.
  for (const m of html.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(m[0], /(https?:)?\/\//i, m[0]);
  }
  assert.doesNotMatch(app, /XMLHttpRequest|sendBeacon|WebSocket|innerHTML|insertAdjacentHTML|document\.write|eval\(/);
  for (const m of app.matchAll(/fetch\(([^)]*)\)/g)) {
    assert.doesNotMatch(m[1], /https?:|\/\//, m[0]);
    assert.doesNotMatch(m[1], /method|body/i, m[0]);
  }
});

test("the page text has the clean-room, no-affiliation and advice notices", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /Not affiliated with any control maker or CAM vendor/);
  assert.match(html, /Findings are advice, not a guarantee/);
  assert.match(html, /Nothing comes from the code, posts or output of other CAM software/);
  assert.match(html, /Your program stays on your computer/);
});
