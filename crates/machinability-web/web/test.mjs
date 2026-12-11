// Tests of the built page (CamCraftLabs#97): the WebAssembly module through the same glue the page
// uses, against the command-line tool, and the page's promises (no upload, no tracking).
// Node 20 or later, no packages.
// Usage: node crates/machinability-web/web/test.mjs <build-dir> <machinability-cli>
//   <machinability-cli> is the command-line tool (target/release/machinability); the test runs
//   `machinability analyze data/machinability/parts/<part>.brep.json --format json` for each part.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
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
// The SolidCraft design reader (CamCraftLabs#255): the page loads it only when a design is dropped.
const { isDesign, loadDesignReader } = await import(pathToFileURL(join(dir, "design.js")).href);
const designs = await loadDesignReader(await readFile(join(dir, "machinability_sc_bg.wasm")));
const DESIGNS = join(dirname(fileURLToPath(import.meta.url)), "../../../tools/solidcraft-parts/designs");
const STORED = join(parts, "../solidcraft");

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

// loft_overhang is compared with the six sides: from the top only, the coarse stored mesh of its
// face 7 makes the CLI call part of that face unreachable (see the test
// loft_overhang_from_the_top_differs_only_by_the_coarse_stored_mesh_of_face_7 in tests/parts.rs).
const SIX_SIDES = new Set(["loft_overhang"]);

for (const p of PARTS) {
  test(`${p}: the page gives the same findings as the command-line tool`, async () => {
    const six = SIX_SIDES.has(p);
    const flags = six ? ["--directions", "6"] : [];
    const out = execFileSync(cli, ["analyze", join(parts, `${p}.brep.json`), "--format", "json", ...flags], { encoding: "utf8" });
    const r = await reader.analyze(`${p}.step`, await readFile(join(parts, `${p}.step`)), six ? { directions: "6" } : undefined);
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

// CamCraftLabs#255: every SolidCraft test design, dropped on the page as it is, gives the same score,
// setups and findings as `machinability analyze <design>.sc`. The CLI reads a design through
// SolidCraft headless and the OpenCascade reader; CI has no SolidCraft, so the reference is that
// output stored for each design (data/machinability/solidcraft/<name>.brep.json, decision
// 33-solidcraft-input items 3 and 4, checked against the designs by the SolidCraft lane). The settings are
// those of expected.json (six sides), whose findings each design must also give.
const EXPECTED = JSON.parse(await readFile(join(parts, "../expected.json"), "utf8")).parts;
const DESIGN_NAMES = (await readdir(DESIGNS)).filter((f) => f.endsWith(".sc")).map((f) => f.slice(0, -3)).sort();
test("the issue's ten test designs and more are in the folder", () => {
  assert.ok(DESIGN_NAMES.length >= 10, DESIGN_NAMES.join(" "));
});
for (const name of DESIGN_NAMES) {
  test(`${name}.sc: the page gives the same findings as the command-line tool`, async () => {
    const step = await designs.toStep(await readFile(join(DESIGNS, `${name}.sc`)));
    assert.equal(step.ok, true, step.error);
    const r = await reader.analyze(`${name}.sc`, step.step, { directions: "6" });
    assert.equal(r.ok, true, r.error);
    const out = execFileSync(cli, ["analyze", join(STORED, `${name}.brep.json`), "--format", "json", "--directions", "6"], { encoding: "utf8" });
    assert.deepEqual(summary(r.analysis), summary(JSON.parse(out)));
    const got = {};
    for (const f of r.analysis.report.findings) got[f.rule_id] = (got[f.rule_id] ?? 0) + 1;
    assert.deepEqual(got, EXPECTED[name].rules, `${name}: the findings of expected.json`);
    const [lo, hi] = EXPECTED[name].score;
    assert.ok(r.analysis.score >= lo && r.analysis.score <= hi, `${name}: score ${r.analysis.score}`);
  });
}
// The page sends a file to the design reader by its name: the two extensions of the CLI, in any case.
test("a design is a file named .sc or .solidcraft", () => {
  for (const name of ["a.sc", "A.SC", "part.solidcraft", "Part.SolidCraft", "x.step.sc"]) assert.equal(isDesign(name), true, name);
  for (const name of ["a.step", "a.stp", "a.scx", "sc", "a.sc.step", "solidcraft", "a.solidcraft.zip"]) assert.equal(isDesign(name), false, name);
});
// The design stays on this computer: the module imports only the clock, random numbers, JavaScript's
// global object and wasm-bindgen's own helpers (names without their hash), and its glue has no address.
test("the design reader imports nothing that could send the design anywhere", async () => {
  const mod = await WebAssembly.compile(await readFile(join(dir, "machinability_sc_bg.wasm")));
  const imports = WebAssembly.Module.imports(mod).map((i) => `${i.module} ${i.kind} ${i.name.replace(/_[0-9a-f]{16}$/, "")}`);
  assert.deepEqual([...new Set(imports)].sort(), [
    "./machinability_sc_bg.js function __wbg___wbindgen_is_undefined",
    "./machinability_sc_bg.js function __wbg___wbindgen_throw",
    "./machinability_sc_bg.js function __wbg_getRandomValues",
    "./machinability_sc_bg.js function __wbg_now",
    "./machinability_sc_bg.js function __wbg_performance",
    "./machinability_sc_bg.js function __wbg_static_accessor_GLOBAL",
    "./machinability_sc_bg.js function __wbg_static_accessor_GLOBAL_THIS",
    "./machinability_sc_bg.js function __wbg_static_accessor_SELF",
    "./machinability_sc_bg.js function __wbg_static_accessor_WINDOW",
    "./machinability_sc_bg.js function __wbindgen_generic",
    "./machinability_sc_bg.js function __wbindgen_init_externref_table",
  ]);
  const glue = await readFile(join(dir, "machinability_sc.js"), "utf8");
  assert.doesNotMatch(glue, /https?:\/\/|XMLHttpRequest|sendBeacon|WebSocket|EventSource|eval\(|new Function/);
  // Its one fetch is of the module itself, and only when no module is given; the page gives one.
  assert.equal([...glue.matchAll(/fetch\(/g)].length, 1);
});
test("what is not a design gets a clear error, and the reader keeps working after it", async () => {
  for (const bad of ["", "ISO-10303-21;", "PK\u0003\u0004garbage"]) {
    const r = await designs.toStep(new TextEncoder().encode(bad));
    assert.equal(r.ok, false, bad);
    assert.ok(r.error.length > 0);
  }
  const ok = await designs.toStep(await readFile(join(DESIGNS, "clean.sc")));
  assert.equal(ok.ok, true, ok.error);
});

// CamCraftLabs#263: the 72 sharp corners of the slot plate are one problem in 72 places; every
// place is kept, and each mark names its group.
test("the slot plate gives one group of 72 sharp corners", async () => {
  // The six sides of expected.json; from the top only (the default) the thin wall is not found.
  const r = await reader.analyze("slot_plate.step", await readFile(join(parts, "slot_plate.step")), { directions: "6" });
  assert.equal(r.ok, true, r.error);
  const a = r.analysis;
  assert.equal(a.problems, "2 problems in 73 places");
  assert.match(a.summary, /^2 problems in 73 places\. Checked: /);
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

// CamCraftLabs#261: the tool direction list, its order and default, the help line, and the
// 4-axis choice giving the CLI's answer.
test("the tool directions default to the top only, and the 4-axis choice matches the CLI", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  const select = html.match(/<select id="directions"[^>]*>([\s\S]*?)<\/select>/)[1];
  const options = [...select.matchAll(/<option value="([^"]+)"( selected)?>([^<]*)<\/option>/g)];
  assert.deepEqual(options.map((m) => m[1]), ["top", "6", "4axis", "3+2"]);
  assert.deepEqual(options.filter((m) => m[2]).map((m) => m[1]), ["top"], "top only is the selected default");
  assert.match(options[0][3], /^3-axis, one setup: from the top only \(\+Z\)/);
  assert.match(options[1][3], /^3-axis, flip the part: any of the 6 sides \(several setups\)/);
  assert.match(options[2][3], /^4-axis indexing: rotary A around X \(top, front, bottom, back, and 45 degrees between\)/);
  assert.match(options[3][3], /^5-axis 3\+2 \(indexed\): the 6 sides and 12 directions at 45 degrees/);
  assert.match(html, /<p id="directions-help"[^>]*>[^<]*Simultaneous 5-axis is not rated/);
  const step = await readFile(join(parts, "three_setups.step"));
  const brep = join(parts, "three_setups.brep.json");
  for (const [page, flags] of [[undefined, []], ["4axis-a", ["--directions", "4axis"]], ["4axis-b-reclamp", ["--directions", "4axis-b-reclamp"]]]) {
    const r = await reader.analyze("three_setups.step", step, page ? { directions: page } : undefined);
    assert.equal(r.ok, true, r.error);
    const out = execFileSync(cli, ["analyze", brep, "--format", "json", ...flags], { encoding: "utf8" });
    assert.deepEqual(summary(r.analysis), summary(JSON.parse(out)), String(page));
  }
  const top = await reader.analyze("three_setups.step", step);
  assert.equal(top.analysis.setups_text, "1 setup: top");
  const four = await reader.analyze("three_setups.step", step, { directions: "4axis-a" });
  assert.equal(four.analysis.setups_text, "2 setups: top, front");
});

// CamCraftLabs#328: the page and the checker agree on every value of the "Tool directions" list.
// Each <option> of the built index.html (and, for 4-axis, each rotary axis with and without the
// re-clamp) goes through the page's own directionsValue() into the module with the page's default
// settings; a refusal fails the test. The example part, with the defaults, gives a score.
const selectOptions = (html, id) => {
  const select = html.match(new RegExp(`<select id="${id}"[^>]*>([\\s\\S]*?)</select>`));
  assert.ok(select, `index.html has <select id="${id}">`);
  return [...select[1].matchAll(/<option value="([^"]*)"( selected)?/g)];
};
const selectValues = (html, id) => selectOptions(html, id).map((m) => m[1]);
async function pageDefaults() {
  const html = await readFile(join(dir, "index.html"), "utf8");
  const radius = html.match(/<input id="radius"[^>]* value="([^"]+)"/)[1];
  return { html, options: { tool_min_radius: Number(radius), material: selectValues(html, "material")[0] } };
}

test("every tool directions choice of the page is accepted by the checker", async () => {
  const { directionsValue } = await import(pathToFileURL(join(dir, "directions.js")).href);
  const { html, options } = await pageDefaults();
  const choices = selectValues(html, "directions");
  const rotaries = selectValues(html, "rotary");
  assert.ok(choices.length >= 4 && rotaries.length >= 2, `${choices} / ${rotaries}`);
  const sent = new Set();
  for (const c of choices) for (const a of rotaries) for (const re of [false, true]) sent.add(directionsValue(c, a, re));
  assert.ok(sent.has("top") && sent.has("4axis-b-reclamp"), [...sent].join(" "));
  const step = await readFile(join(dir, "example.step"));
  for (const directions of sent) {
    const r = await reader.analyze("example.step", step, { ...options, directions });
    assert.equal(r.ok, true, `directions "${directions}": ${r.error}`);
    assert.ok(Number.isFinite(r.analysis.score), directions);
  }
});

test("the example part loads with the page's default settings and gives a score", async () => {
  const { html, options } = await pageDefaults();
  const selected = selectOptions(html, "directions").filter((m) => m[2]).map((m) => m[1]);
  assert.deepEqual(selected, ["top"], "the page's default choice");
  const step = await readFile(join(dir, "example.step"));
  const r = await reader.analyze("example.step", step, { ...options, directions: selected[0] });
  assert.equal(r.ok, true, r.error);
  assert.ok(r.analysis.score >= 0 && r.analysis.score < 100, String(r.analysis.score));
  assert.deepEqual(r.analysis.report.findings.map((f) => f.rule_id), Array(10).fill("MACH-UNDERCUT"));
  // The page's defaults are the module's defaults: the same answer as with no options.
  assert.deepEqual(summary(r.analysis), summary((await reader.analyze("example.step", step)).analysis));
  // The page asks the server for the module and the example each time (no stale cached checker).
  const app = await readFile(join(dir, "app.js"), "utf8");
  assert.match(app, /fetch\("machinability_web\.wasm", \{ cache: "no-cache" \}\)/);
  assert.match(app, /fetch\("example\.step", \{ cache: "no-cache" \}\)/);
});

// CamCraftLabs#261, the two items added by the owner: a 3 mm default radius with a list of common
// tools, and a plain summary (the CLI's text) for a part with no findings.
test("the smallest tool radius defaults to 3 mm and lists common tools", async () => {
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /<input id="radius"[^>]* value="3"[^>]* list="radius-tools"/);
  const list = html.match(/<datalist id="radius-tools">([\s\S]*?)<\/datalist>/)[1];
  const tools = [...list.matchAll(/<option value="([^"]+)" label="([^"]+)">/g)].map((m) => [Number(m[1]), m[2]]);
  // each radius is half the diameter of its label; inch sizes at 25.4 mm
  for (const [r, label] of tools) {
    const m = label.match(/^(\d+) mm|^(\d+)\/(\d+) inch/);
    const dia = m[1] ? Number(m[1]) : (25.4 * Number(m[2])) / Number(m[3]);
    assert.ok(Math.abs(r - dia / 2) < 0.006, `${label}: R${r}`);
  }
  assert.ok(tools.some(([r, l]) => r === 3 && /default/.test(l)));
  assert.match(html, /<p id="radius-help"[^>]*>[^<]*Molds and dies often use smaller tools/);
  const slot = await reader.analyze("deep_slot.step", await readFile(join(parts, "deep_slot.step")));
  assert.ok(slot.analysis.report.findings.some((f) => f.rule_id === "MACH-SMALL-FEATURE"), "a 6 mm tool does not fit the 3 mm slot");
  const old = await reader.analyze("deep_slot.step", await readFile(join(parts, "deep_slot.step")), { tool_min_radius: 1 });
  assert.ok(!old.analysis.report.findings.some((f) => f.rule_id === "MACH-SMALL-FEATURE"));
});

test("a part with no findings gets the CLI's plain summary, linked to the notes", async () => {
  const r = await reader.analyze("clean.step", await readFile(join(parts, "clean.step")));
  assert.equal(r.analysis.report.findings.length, 0);
  // The checks are listed in rule-id order (Rules.rules is a BTreeMap), so only the start of
  // the list is pinned, and each check that ran must be named in it.
  assert.match(r.analysis.summary, /^No problems found: all faces reachable in 1 setup \(top\)\. Checked: /);
  assert.ok(r.analysis.checks.length > 0);
  const checked = r.analysis.summary.slice(r.analysis.summary.indexOf("Checked: "));
  for (const c of r.analysis.checks) assert.ok(checked.includes(c), `${c} not in: ${checked}`);
  assert.match(r.analysis.summary, /Not checked: see the notes below\.$/);
  const text = execFileSync(cli, ["analyze", join(parts, "clean.brep.json")], { encoding: "utf8" });
  assert.ok(text.includes(r.analysis.summary), text);
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /<section id="notes">/);
  const app = await readFile(join(dir, "app.js"), "utf8");
  for (const js of ["app.js", "findings.js"]) {
    assert.doesNotMatch(await readFile(join(dir, js), "utf8"), /No findings\./, `${js} has the old text`);
  }
  assert.match(app, /link\.href = "#notes"/);
  assert.match(app, /list\.show\(a\.report\.findings, a\.marks, r\.cards \?\? \[\], noFindings\(a\.summary\)\)/);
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
// The options are those the stored fixed parts were made with (before CamCraftLabs#261 changed
// the defaults): a 1 mm tool (R1.3 fillets) and the six sides, where slot_plate's thin wall is found.
test("Apply fix rounds the sharp corners and the changed STEP checks clean", async () => {
  const options = { tool_min_radius: 1, directions: "6" };
  for (const [p, corners, left] of [["sharp_corner", 4, []], ["slot_plate", 72, ["MACH-THIN-WALL"]]]) {
    const bytes = await readFile(join(parts, `${p}.step`));
    const r = await reader.fix(`${p}.step`, bytes, { rule: "MACH-SHARP-CORNER", options, stamp: "2026-12-10T00:00:00" });
    assert.equal(r.ok, true, r.error);
    assert.equal(r.outcome.corners, corners);
    assert.equal(r.outcome.gone.length, corners);
    assert.deepEqual(r.analysis.report.findings.map((f) => f.rule_id), left);
    const again = await reader.analyze(`${p}-fixed.step`, new TextEncoder().encode(r.step), options);
    assert.equal(again.ok, true, again.error);
    assert.deepEqual(summary(again.analysis), summary(r.analysis));
  }
  const bad = await reader.fix("slot_plate.step", await readFile(join(parts, "slot_plate.step")), { rule: "MACH-SHARP-CORNER", options, radius: 2.5 });
  assert.equal(bad.ok, false);
  assert.match(bad.error, /too short/);
  assert.equal(bad.step, undefined);
});

// The hole and radius fixes (CamCraftLabs#312): the page does not change them, but its answer says
// what each fix of the SolidCraft plugin would do on each finding, or why it cannot, and the
// card shows that text (list.js fixTexts).
test("the answer lists the hole fixes of each hole finding as text", async () => {
  const options = { tool_min_radius: 1, directions: "6" };
  const r = await reader.analyze("deep_hole.step", await readFile(join(parts, "deep_hole.step")), options);
  assert.equal(r.ok, true, r.error);
  const rules = r.analysis.report.findings.map((f) => f.rule_id);
  const of = (rule, action) => r.fixes.find((o) => rules[o.finding - 1] === rule && o.action === action);
  // No drill-point bottom: SolidCraft's cone cut does not read back (CamCraftLabs#355 review).
  assert.equal(r.fixes.some((o) => o.action === "drill-point"), false, JSON.stringify(r.fixes));
  assert.equal(of("MACH-HOLE-FLAT-BOTTOM", "through")?.ok, false);
  assert.equal(of("MACH-HOLE-DEEP", "through")?.ok, false);
  assert.match(of("MACH-HOLE-DEEP", "through").text, /from the other side/);
  assert.equal(of("MACH-HOLE-DEEP", "shorten")?.ok, true);
  const clean = await reader.analyze("clean.step", await readFile(join(parts, "clean.step")), options);
  assert.deepEqual(clean.fixes, []);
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
  for (const name of ["app.js", "directions.js", "glue.js", "view.js", "findings.js", "list.js", "theme.js", "design.js"]) {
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
      // A plain relative file, with at most the cache mode (CamCraftLabs#328).
      assert.match(m[1], /^\s*"[A-Za-z0-9_.-]+"\s*(,\s*\{\s*cache:\s*"no-cache"\s*\}\s*)?$/, `${name}: fetch of a relative file only: ${m[0]}`);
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
