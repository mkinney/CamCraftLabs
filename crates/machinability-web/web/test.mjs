// Tests of the built page (CamCraftLabs#97): the WebAssembly module through the same glue the page
// uses, against the command-line tool, and the page's promises (no upload, no tracking).
// Node 20 or later, no packages.
// Usage: node crates/machinability-web/web/test.mjs <build-dir> <machinability-cli>
//   <machinability-cli> is the command-line tool (target/release/machinability); the test runs
//   `machinability analyze data/machinability/parts/<part>.brep.json --format json` for each part.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

const [buildArg, cliArg] = process.argv.slice(2);
assert.ok(buildArg && cliArg, "usage: node test.mjs <build-dir> <machinability-cli>");
const dir = resolve(buildArg);
const cli = resolve(cliArg);
const parts = join(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability/parts");
// Every test part that expected.json names, so a new part cannot be left out of this test.
const PARTS = Object.keys(JSON.parse(await readFile(join(parts, "../expected.json"), "utf8")).parts).sort();
assert.ok(PARTS.length >= 10, `expected.json names ${PARTS.length} parts`);

const { load } = await import(pathToFileURL(join(dir, "glue.js")).href);
const reader = await load(await readFile(join(dir, "machinability_web.wasm")));

// What must be the same: each rule with its severity and count, the setups, the score, the verdict
// and the faces that each finding marks.
function summary(a) {
  const by = {};
  for (const f of a.report.findings) {
    const k = `${f.rule_id} ${f.severity}`;
    by[k] = (by[k] ?? 0) + 1;
  }
  return {
    rules: Object.fromEntries(Object.entries(by).sort()),
    setups: a.setups,
    directions: a.setup_directions,
    score: Math.round(a.score * 10) / 10,
    verdict: a.verdict,
    marks: a.marks.map((m) => [m.rule_id, m.faces, m.group]),
    groups: a.groups.map((g) => [g.rule_id, g.severity, g.count, g.findings]),
    summary: a.summary,
  };
}

for (const p of PARTS) {
  test(`${p}: the page gives the same findings as the command-line tool`, async () => {
    const out = execFileSync(cli, ["analyze", join(parts, `${p}.brep.json`), "--format", "json"], { encoding: "utf8" });
    const r = await reader.analyze(`${p}.step`, await readFile(join(parts, `${p}.step`)));
    assert.equal(r.ok, true, r.error);
    assert.deepEqual(summary(r.analysis), summary(JSON.parse(out)));
    // Every finding has the reason, its source and a suggestion, as in the CLI.
    for (const f of r.analysis.report.findings) {
      assert.ok(f.what && f.why.text && f.why.source.document && f.suggestions.length > 0, f.rule_id);
    }
    // The 3D view gets a mesh for every face, and every marked face is in it.
    const ids = new Set(r.faces.map((f) => f.id));
    for (const m of r.analysis.marks) for (const id of m.faces) assert.ok(ids.has(id), `${p}: face ${id}`);
  });
}

// CamCraftLabs#263: the 72 sharp corners of the slot plate are one problem in 72 places; every
// place is kept, and each mark names its group.
test("the slot plate gives one group of 72 sharp corners", async () => {
  const r = await reader.analyze("slot_plate.step", await readFile(join(parts, "slot_plate.step")));
  assert.equal(r.ok, true, r.error);
  const a = r.analysis;
  assert.equal(a.summary, "2 problems in 73 places");
  assert.deepEqual(
    a.groups.map((g) => [g.rule_id, g.count]),
    [["MACH-SHARP-CORNER", 72], ["MACH-THIN-WALL", 1]],
  );
  assert.equal(a.report.findings.length, 73);
  a.marks.forEach((m, i) => assert.ok(a.groups[m.group].findings.includes(i), `finding ${i}`));
  const corners = a.deductions.find((d) => d.rule_id === "MACH-SHARP-CORNER");
  assert.deepEqual([corners.problems, corners.count, corners.points], [1, 72, 31.25]);
});

test("bad input gives an error answer, and the module keeps working after it", async () => {
  for (const bad of ["", "not a step file", "ISO-10303-21;\nDATA;\n#1=(((;\n", "\u0000ÿ".repeat(1000)]) {
    const r = await reader.analyze("bad.step", new TextEncoder().encode(bad));
    assert.equal(r.ok, false);
    assert.ok(r.error.length > 0);
  }
  const r = await reader.analyze("x.step", await readFile(join(parts, "clean.step")), { directions: "+q" });
  assert.equal(r.ok, false);
  const ok = await reader.analyze("clean.step", await readFile(join(parts, "clean.step")));
  assert.equal(ok.ok, true);
  assert.equal(ok.analysis.score, 100);
});

// The example is the undercut test part: the same findings as the CLI on undercut.brep.json, and the
// 10 MACH-UNDERCUT of data/machinability/expected.json. The split between will_fail and costly is not
// pinned: one face is near the 98% line, and its side differs between CPUs (CLI and page agree).
test("the example part of the page is a test part", async () => {
  const r = await reader.analyze("example.step", await readFile(join(dir, "example.step")));
  assert.equal(r.ok, true, r.error);
  const out = execFileSync(cli, ["analyze", join(parts, "undercut.brep.json"), "--format", "json"], { encoding: "utf8" });
  assert.deepEqual(summary(r.analysis), summary(JSON.parse(out)));
  const ids = r.analysis.report.findings.map((f) => f.rule_id);
  assert.deepEqual(ids, Array(10).fill("MACH-UNDERCUT"));
});

// CamCraftLabs#269: every finding has a card with a close-up of the part, the sketch of its rule
// and its sources one by one; a web address of a source is given apart, so the page can link it.
test("every finding has a card with two pictures and its sources", async () => {
  let links = 0;
  for (const p of PARTS) {
    const r = await reader.analyze(`${p}.step`, await readFile(join(parts, `${p}.step`)));
    assert.equal(r.ok, true, r.error);
    assert.equal(r.cards.length, r.analysis.report.findings.length, p);
    // A problem in several places is one card (CamCraftLabs#263): its first finding has the
    // close-up, numbered as the group; the other places have none.
    const firsts = new Map(r.analysis.groups.map((g) => [g.findings[0], g.id]));
    r.analysis.report.findings.forEach((f, i) => {
      const c = r.cards[i];
      assert.ok(f.what.startsWith(`${c.title}`), `${p}: ${f.what}`);
      if (firsts.has(i))
        assert.match(c.closeup, new RegExp(`^<svg [^>]*aria-label="Close-up of finding ${firsts.get(i) + 1}: `), `${p}: close-up ${i}`);
      else assert.equal(c.closeup, "", `${p}: no close-up for place ${i}`);
      assert.match(c.sketch, /^<svg [^>]*viewBox="0 0 240 150"/, `${p}: sketch of ${f.rule_id}`);
      assert.doesNotMatch(c.closeup + c.sketch, /<script|href|<image|<foreignObject/i, p);
      assert.ok(c.sources.length >= 1, `${p}: sources of ${f.rule_id}`);
      for (const s of c.sources) {
        if (s.url) {
          assert.match(s.url, /^https?:\/\/[^\s,]+$/, s.url);
          links += 1;
        }
      }
    });
  }
  assert.ok(links > 0, "some source has a web address");
});

// "Apply fix" (CamCraftLabs#264) through the glue: the corners are rounded, the check after it
// has no MACH-SHARP-CORNER, the changed STEP reads again with the same findings, and a fix the
// page cannot do exactly is refused with a message.
test("Apply fix rounds the sharp corners and the changed STEP checks clean", async () => {
  for (const [p, corners, left] of [["sharp_corner", 4, []], ["slot_plate", 72, ["MACH-THIN-WALL"]]]) {
    const bytes = await readFile(join(parts, `${p}.step`));
    const r = await reader.fix(`${p}.step`, bytes, { rule: "MACH-SHARP-CORNER", stamp: "2026-12-10T00:00:00" });
    assert.equal(r.ok, true, r.error);
    assert.equal(r.outcome.corners, corners);
    assert.equal(r.outcome.gone.length, corners);
    assert.deepEqual(r.analysis.report.findings.map((f) => f.rule_id), left);
    const again = await reader.analyze(`${p}-fixed.step`, new TextEncoder().encode(r.step));
    assert.equal(again.ok, true, again.error);
    assert.deepEqual(summary(again.analysis), summary(r.analysis));
  }
  const bad = await reader.fix("slot_plate.step", await readFile(join(parts, "slot_plate.step")), { rule: "MACH-SHARP-CORNER", radius: 2.5 });
  assert.equal(bad.ok, false);
  assert.match(bad.error, /too short/);
  assert.equal(bad.step, undefined);
});

test("the page makes no request except to its own files", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  // The real policy is the content of the CSP meta tag (not a comment), and it is exactly this.
  const stripped = html.replace(/<!--[\s\S]*?-->/g, "");
  const metas = [...stripped.matchAll(/<meta\s+http-equiv="Content-Security-Policy"\s+content="([^"]*)"\s*>/gi)];
  assert.equal(metas.length, 1, "one CSP meta tag");
  assert.equal(
    metas[0][1],
    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src data:; connect-src 'self'; form-action 'none'; base-uri 'none'",
  );
  // Only anchors may point outside; no script, link, img, iframe, form or style import.
  for (const m of stripped.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(m[0], /(https?:)?\/\//i, m[0]);
  }
  // The page's scripts: no network call except fetch of a plain relative file, no URL in a
  // variable, no image or beacon, no dynamic code. The one image source is svgUrl(), a data: URL
  // of a picture that the analysis drew (CamCraftLabs#269).
  for (const name of ["app.js", "glue.js", "view.js", "findings.js", "list.js"]) {
    const js = await readFile(join(dir, name), "utf8");
    assert.doesNotMatch(
      js,
      /XMLHttpRequest|sendBeacon|WebSocket|EventSource|new Image|importScripts|import\(|innerHTML|insertAdjacentHTML|document\.write|eval\(|new Function|navigator\[|window\.open|\.assign\(|location\.(href\s*=|replace\()|location\s*=[^=]|\.src\s*=(?!\s*svgUrl\()|setAttribute\(\s*["'`](src|href)|\.href\s*=\s*["'`]?(https?:|\/\/)/,
      name,
    );
    for (const m of js.matchAll(/const svgUrl = [^\n]*/g)) {
      assert.match(m[0], /^const svgUrl = \(svg\) => `data:image\/svg\+xml;charset=utf-8,\$\{encodeURIComponent\(svg\)\}`;$/, m[0]);
    }
    for (const m of js.matchAll(/fetch\(([^)]*)\)/g)) {
      assert.match(m[1], /^\s*"[A-Za-z0-9_.-]+"\s*$/, `${name}: fetch of a relative file only: ${m[0]}`);
    }
    assert.doesNotMatch(js, /https?:\/\//, `${name}: no external URL`);
  }
});

test("the page text has the clean-room, no-affiliation, advice and privacy notices", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /Your file stays on your computer/);
  assert.match(html, /Findings are advice, not a guarantee/);
  assert.match(html, /Not affiliated with any CAD, CAM or design-for-manufacturing vendor/);
  assert.match(html, /Nothing comes from the code, rules or output of other CAD, CAM or design-for-manufacturing software/);
});
