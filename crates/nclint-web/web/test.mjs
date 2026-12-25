// Tests of the built page (CamCraftLabs#27): the WebAssembly module through the same glue the
// page uses, and the page's promises (no upload, no tracking). Node 20 or later, no packages.
// Usage: node crates/nclint-web/web/test.mjs <build-dir>   (see crates/nclint-web/build.sh)

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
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

test("the controls come sorted by maker, then title, each with its maker (CamCraftLabs#520)", () => {
  const key = (c) => [c.maker.toLowerCase(), c.title.toLowerCase(), c.id];
  const keys = linter.controls().map(key);
  const cmp = (a, b) => {
    for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1;
    return 0;
  };
  assert.deepEqual(keys, [...keys].sort(cmp));
  for (const c of linter.controls()) assert.ok(c.maker, c.id);
});

test("a seeded faulty program shows the expected findings with citations", () => {
  const r = linter.lint("fanuc-0if-mc", example);
  assert.equal(r.ok, true);
  // X55 without a decimal point (line 5), G73 without Q (line 6): one rule each, nothing else.
  assert.deepEqual(
    r.findings.map((f) => [f.line, f.rule]),
    [[5, "FANUC-0IF-MC-01"], [6, "FANUC-0IF-MC-06"]],
  );
  for (const f of r.findings) {
    assert.ok(f.doc && f.page > 0 && f.fact && f.fact_url.startsWith("https://"), f.rule);
  }
});

test("a macro statement and CR line ends are listed as not checked, not as a clean program", () => {
  const lines = ["O1000", "G90 G54 G00 X0. Y0.", "G01 X5. Y5. Z[0] F100.", "M30", ""];
  const r = linter.lint("fanuc-0if-mc", lines.join("\n"));
  assert.deepEqual(r.findings, []);
  assert.deepEqual(r.unchecked, [{ line: 3, reason: "macro statement", block: lines[2] }]);
  const cr = linter.lint("fanuc-0if-mc", lines.join("\r"));
  assert.deepEqual(cr.unchecked.map((u) => u.line), [1, 3]);
  assert.deepEqual(linter.lint("fanuc-0if-mc", example).unchecked, []);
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

// CamCraftLabs#1086: the taper of a wire EDM program against the limit of its machine.
test("the taper check compares a program with the machine, or says that it was skipped", () => {
  const program = "G51 T40.\nG01 X10.\nM02\n";
  const inputs = { control: "charmilles-wedm", machine: "robofil-240", thickness: "50", setup: "standard" };
  const levels = (more) => linter.taper({ ...inputs, ...more }, program).items.map((i) => i.severity);
  assert.deepEqual(levels({}), ["error"]);
  const { setups } = linter.machines().find((m) => m.id === "robofil-240");
  assert.deepEqual(levels({ setup: setups.find((s) => s.includes("kit")) }), []);
  assert.deepEqual(levels({ machine: "" }), ["note"]);
  assert.equal(linter.taper({ ...inputs, control: "grbl" }, program).wire, false);
});

// CamCraftLabs#379: the size limit, by the file's size on the page and again in the module.
test("a file over 64 MB is refused by its size; one of exactly 64 MB is taken", async () => {
  const { MAX_FILE_MB, tooLarge } = await import(pathToFileURL(join(dir, "files.js")).href);
  const cap = 64 * 1024 * 1024;
  assert.equal(MAX_FILE_MB, 64);
  assert.equal(tooLarge({ name: "a.nc", size: cap }), null);
  assert.equal(tooLarge({ name: "a.nc", size: cap + 1 }), "a.nc is larger than 64 MB, the most this page reads. It was not read.");
});

test("the module refuses a pasted program over the limit, and works after it", () => {
  const r = linter.lint("grbl", " ".repeat(65 * 1024 * 1024));
  assert.deepEqual(r, { ok: false, error: "the program is larger than 64 MB" });
  assert.equal(linter.lint("fanuc-0if-mc", example).findings.length, 2);
});

test("the page makes no request except to its own files", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  // The real policy is the content of the CSP meta tag (not a comment), and it is exactly this.
  const stripped = html.replace(/<!--[\s\S]*?-->/g, "");
  const metas = [...stripped.matchAll(/<meta\s+http-equiv="Content-Security-Policy"\s+content="([^"]*)"\s*>/gi)];
  assert.equal(metas.length, 1, "one CSP meta tag");
  assert.equal(
    metas[0][1],
    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'",
  );
  // Only anchors may point outside; no script, link, img, iframe, form or style import.
  for (const m of stripped.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(m[0], /(https?:)?\/\//i, m[0]);
  }
  // The page's scripts: no network call except fetch of a plain relative file, no URL in a
  // variable, no image or beacon, no dynamic code.
  for (const name of ["app.js", "glue.js", "files.js", "taper.js"]) {
    const js = await readFile(join(dir, name), "utf8");
    assert.doesNotMatch(
      js,
      /XMLHttpRequest|sendBeacon|WebSocket|EventSource|new Image|importScripts|import\(|innerHTML|insertAdjacentHTML|document\.write|eval\(|new Function|navigator\[|window\.open|\.assign\(|location\.(href\s*=|replace\()|location\s*=[^=]|\.src\s*=|\.href\s*=\s*["'`]?(https?:|\/\/)/,
      name,
    );
    for (const m of js.matchAll(/fetch\(([^)]*)\)/g)) {
      assert.match(m[1], /^\s*"[A-Za-z0-9_.-]+"\s*$/, `${name}: fetch of a relative file only: ${m[0]}`);
    }
    assert.doesNotMatch(js, /https?:\/\//, `${name}: no external URL`);
  }
});

test("the page text has the clean-room, no-affiliation and advice notices", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /Not affiliated with any control maker or CAM vendor/);
  assert.match(html, /Findings are advice, not a guarantee/);
  assert.match(html, /Nothing comes from the code, posts or output of other CAM software/);
  assert.match(html, /Your program stays on your computer/);
});

test("the smoke server serves the build with the right types and answers a malformed path with 400", async () => {
  // The smoke test's own static server (web/smoke-server.mjs), pinned here so the CI step keeps
  // it honest: the .wasm type matters to the page, and a malformed percent-escape must not
  // throw in the request handler.
  const { startServer } = await import("./smoke-server.mjs");
  const { server, url } = await startServer(dir);
  try {
    const js = await fetch(new URL("glue.js", url));
    assert.equal(js.status, 200);
    assert.ok(js.headers.get("content-type")?.startsWith("text/javascript"), "glue.js type");
    const wasm = await fetch(new URL("nclint_web.wasm", url));
    assert.equal(wasm.status, 200);
    assert.equal(wasm.headers.get("content-type"), "application/wasm", "the wasm type matters");
    assert.equal((await fetch(new URL("/%E0", url))).status, 400, "a malformed path gives 400");
    // A folder address gives the folder's index.html, as on the live site (CamCraftLabs#427).
    const parent = await startServer(dirname(resolve(dir)));
    try {
      const page = await fetch(new URL(`${basename(resolve(dir))}/`, parent.url));
      assert.equal(page.status, 200, "a folder address");
      assert.ok(page.headers.get("content-type")?.startsWith("text/html"), "a folder address gives its page");
    } finally {
      parent.server.close();
      parent.server.closeAllConnections();
    }
  } finally {
    server.close();
    server.closeAllConnections();
  }
});
