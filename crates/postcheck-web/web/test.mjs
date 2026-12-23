// Tests of the built page (CamCraftLabs#663): the WebAssembly module through the same glue the
// page uses, the machine limits form, and the page's promises (no upload, no tracking). Original
// code in the form of the nc-lint page's test. Node 20 or later, no packages.
// Usage: node crates/postcheck-web/web/test.mjs <build-dir>   (see crates/postcheck-web/build.sh)

import "./test-app-failure.mjs";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";

const arg = process.argv[2];
assert.ok(arg, "usage: node test.mjs <build-dir>");
const dir = resolve(arg);
const part = (name) => import(pathToFileURL(join(dir, name)).href);
const { load } = await part("glue.js");
const { limitsJson, notGiven, tableNote } = await part("limits.js");
const checker = await load(await readFile(join(dir, "postcheck_web.wasm")));
const example = await readFile(join(dir, "example.nc"), "utf8");
const EMPTY = { units: "in", source: "", x: ["", ""], y: ["", ""], z: ["", ""], spindle_max: "", feed_max: "" };

test("the module lists the four controls", () => {
  assert.deepEqual(checker.controls().map((c) => c.id), ["tormach-pathpilot", "linuxcnc", "haas-ngc-mill", "fanuc-0if-mc"]);
});

test("the seeded program shows its faults with citations", async () => {
  const r = await checker.check("tormach-pathpilot", "", example);
  assert.equal(r.ok, true);
  assert.deepEqual(r.findings.map((f) => [f.line, f.check]), [
    [10, "arc-radius"],
    [12, "cycle-words"],
    [17, "length-after-change"],
    [20, "machine-move-mode"],
  ]);
  for (const f of r.findings) assert.ok(f.cite.source && f.cite.page > 0 && f.cite.claim, f.check);
  assert.match(r.rules_url, /^https:\/\/github\.com\/mkinney\/CamCraftLabs\/blob\/[^/]+\/crates\/camcraft-postcheck\/bindings\/tormach-pathpilot\.json$/);
});

test("every control checks the program; an unknown one, no program and non-ASCII text give a result", async () => {
  for (const c of checker.controls()) assert.equal((await checker.check(c.id, "", example)).ok, true, c.id);
  assert.equal((await checker.check("nope", "", example)).ok, false);
  assert.equal((await checker.check("linuxcnc", "", "")).blocks, 0);
  assert.equal((await checker.check("linuxcnc", "", "(Größe ✓ 部品)\nG20 G54\n")).ok, true);
});

test("typed limits reach the checker, and each one left empty is named", async () => {
  assert.equal(limitsJson(EMPTY), "");
  assert.deepEqual(notGiven(""), ["travel X", "travel Y", "travel Z", "highest spindle speed", "highest feed"]);
  const limits = limitsJson({ ...EMPTY, x: [" -6", "1.5 "], spindle_max: "2000" });
  assert.deepEqual(JSON.parse(limits), { units: "in", source: "typed on this page", x: [-6, 1.5], spindle_max: 2000 });
  assert.deepEqual(notGiven(limits), ["travel Y", "travel Z", "highest feed"]);
  const r = await checker.check("tormach-pathpilot", limits, example);
  const hits = r.findings.filter((f) => f.cite.basis === "limits").map((f) => f.line);
  // S3000 (line 6) is over the spindle maximum, X2 (line 12) past the travel.
  assert.deepEqual(hits, [6, 12]);
});

test("a limit that is not clear is refused, never dropped", () => {
  for (const [change, message] of [
    [{ x: ["-6", ""] }, /Travel X: give both ends/],
    [{ y: ["3", "-3"] }, /Travel Y: the first number must not exceed the second/],
    [{ z: ["-4,5", "0"] }, /Travel Z from: "-4,5" is not a number/],
    [{ spindle_max: "10k" }, /Highest spindle speed: "10k" is not a number/],
    [{ feed_max: "-1" }, /Highest feed: must be nonnegative/],
    [{ feed_max: "Infinity" }, /Highest feed: "Infinity" is not a number/],
  ]) {
    assert.throws(() => limitsJson({ ...EMPTY, ...change }), message);
  }
});

test("decimal overflow is refused in every limit field before JSON can drop it", () => {
  for (const huge of ["9".repeat(309), `-${"9".repeat(309)}`]) {
    for (const axis of ["x", "y", "z"]) {
      for (const end of [0, 1]) {
        const range = ["0", "1"];
        range[end] = huge;
        assert.throws(() => limitsJson({ ...EMPTY, [axis]: range }), /must be finite/);
      }
    }
    for (const key of ["spindle_max", "feed_max"]) {
      assert.throws(() => limitsJson({ ...EMPTY, [key]: huge }), /must be finite/);
    }
  }
});

test("zero maxima and equal travel endpoints reach the checker and are enforced", async () => {
  const limits = limitsJson({ ...EMPTY, units: "mm", x: ["0", "0"], spindle_max: "0", feed_max: "0" });
  assert.deepEqual(JSON.parse(limits), {
    units: "mm", source: "typed on this page", x: [0, 0], spindle_max: 0, feed_max: 0,
  });
  assert.deepEqual(notGiven(limits), ["travel Y", "travel Z"]);
  const r = await checker.check("linuxcnc", limits, "G21 G17 G90 G54 G94 G97\nS1 M3\nG0 X0 Y0 Z0\nG1 X1 F1\n");
  assert.equal(r.ok, true);
  for (const id of ["soft-limit", "spindle-max", "feed-max"]) {
    assert.ok(r.findings.some((f) => f.check === id && f.cite.basis === "limits"), id);
  }
});

test("a typed tool table reaches the checker, and the page says when there is none", async () => {
  const limits = limitsJson({ ...EMPTY, tools: "1-20, 99 " });
  assert.deepEqual(JSON.parse(limits), { units: "in", source: "typed on this page", tools: [[1, 20], 99] });
  const program = "G20 G17 G90 G54 G94\nT99 M6\nT21 M6\nM30\n";
  const r = await checker.check("linuxcnc", limits, program);
  assert.deepEqual(r.findings.map((f) => [f.line, f.check]), [[3, "tool-not-in-table"]]);
  assert.equal(tableNote(limits, r.tool_table, r.title), null);
  const without = await checker.check("linuxcnc", "", program);
  assert.deepEqual(without.findings, []);
  assert.match(tableNote("", without.tool_table, without.title), /no tool table is typed in/);
  const haas = await checker.check("haas-ngc-mill", limits, program);
  assert.match(tableNote(limits, haas.tool_table, haas.title), /not used.*Haas/);
  assert.equal(tableNote("", haas.tool_table, haas.title), null);
});

test("a tool table that is not clear is refused, never dropped", () => {
  for (const tools of ["1,,3", "1;2", "-1", "1.5", "T1", "1-", "1234567890"]) {
    assert.throws(() => limitsJson({ ...EMPTY, tools }), /is not a tool number or a range/, tools);
  }
  assert.throws(() => limitsJson({ ...EMPTY, tools: "9-3" }), /must not exceed the second/);
  assert.equal(limitsJson({ ...EMPTY, tools: "  " }), "");
});

test("a file over 64 MB is refused by its size, and a pasted program by the module, which works after it", async () => {
  const { MAX_FILE_MB, tooLarge } = await part("files.js");
  const cap = 64 * 1024 * 1024;
  assert.equal(MAX_FILE_MB, 64);
  assert.equal(tooLarge({ name: "a.nc", size: cap }), null);
  assert.equal(tooLarge({ name: "a.nc", size: cap + 1 }), "a.nc is larger than 64 MB, the most this page reads. It was not read.");
  const r = await checker.check("linuxcnc", "", " ".repeat(65 * 1024 * 1024));
  assert.deepEqual(r, { ok: false, error: "the program is larger than 64 MB" });
  assert.equal((await checker.check("tormach-pathpilot", "", example)).findings.length, 4);
});

test("a program too large for the module's memory gives an answer, and the next check works", async () => {
  // Short blocks are the worst case: 22 million of them need more than the 4 GB a module can have.
  const r = await checker.check("linuxcnc", "", "X1\n".repeat(21 * 1024 * 1024));
  assert.deepEqual(r, { ok: false, error: "the checker stopped: the program may be too large for this browser's memory" });
  assert.equal((await checker.check("tormach-pathpilot", "", example)).findings.length, 4);
});

test("the page makes no request except to its own files", async () => {
  const html = (await readFile(join(dir, "index.html"), "utf8")).replace(/<!--[\s\S]*?-->/g, "");
  const metas = [...html.matchAll(/<meta\s+http-equiv="Content-Security-Policy"\s+content="([^"]*)"\s*>/gi)];
  assert.equal(metas.length, 1, "one CSP meta tag");
  assert.equal(
    metas[0][1],
    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'",
  );
  // Only anchors may point outside; no script, link, img, iframe, form or style import.
  for (const m of html.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(m[0], /(https?:)?\/\//i, m[0]);
  }
  // The page's scripts: no network call except fetch of a plain relative file, no beacon, no
  // dynamic code, no HTML from text.
  for (const name of ["app.js", "glue.js", "files.js", "limits.js"]) {
    const js = await readFile(join(dir, name), "utf8");
    assert.doesNotMatch(
      js,
      /XMLHttpRequest|sendBeacon|WebSocket|EventSource|new Image|importScripts|import\(|innerHTML|insertAdjacentHTML|document\.write|eval\(|new Function|navigator\[|window\.open|location\.(href\s*=|replace\(|assign\()|location\s*=[^=]|\.src\s*=|\.href\s*=\s*["'`]/,
      name,
    );
    for (const m of js.matchAll(/fetch\(([^)]*)\)/g)) {
      assert.match(m[1], /^\s*"[A-Za-z0-9_.-]+(\?v=[0-9a-f]{12})?"\s*$/, `${name}: fetch of a relative file only: ${m[0]}`);
    }
    assert.doesNotMatch(js, /https?:\/\//, `${name}: no external URL`);
  }
});

test("the page text has the clean-room, no-affiliation and advice notices", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  for (const text of [
    /Not affiliated with any control maker or CAM vendor/,
    /Findings are advice, not a guarantee/,
    /Nothing comes from the code, posts or output of other CAM software/,
    /Your program stays on your computer/,
  ]) {
    assert.match(html, text);
  }
});
