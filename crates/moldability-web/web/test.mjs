// Tests of the built moldability page (CamCraftLabs#428): the WebAssembly module through the same
// glue the page uses, against data/mold/expected.json and the command-line tool, and the page's
// promises (no upload, no tracking). Node 20 or later, no packages.
// Usage: node crates/moldability-web/web/test.mjs <build-dir> <mold-cli>
//   <mold-cli> is the command-line tool (target/release/mold).

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";
import { checkNoRequests, checkNotices } from "../../machinability-web/web/page-scan.mjs";
import "./test-presses.mjs"; // the list of injection presses (CamCraftLabs#1672)

const [buildArg, cliArg] = process.argv.slice(2);
assert.ok(buildArg && cliArg, "usage: node test.mjs <build-dir> <mold-cli>");
const dir = resolve(buildArg);
const cli = resolve(cliArg);
const data = join(dirname(fileURLToPath(import.meta.url)), "../../../data/mold");
const CASES = Object.entries(JSON.parse(await readFile(join(data, "expected.json"), "utf8")).parts);
assert.ok(CASES.length >= 16, `expected.json names ${CASES.length} cases`);

const built = (name) => import(pathToFileURL(join(dir, name)).href);
const { open } = await built("glue.js");
const { buildCards } = await built("list.js");
const files = await built("mold-files.js");
const settings = await built("mold-settings.js");
const module = await open(await readFile(join(dir, "moldability_web.wasm")));
const check = (name, bytes, options = {}) => module.call("check", name, options, bytes);
const step = (part) => readFile(join(data, "parts", `${part}.step`));
const html = await readFile(join(dir, "index.html"), "utf8");
const scripts = (await readdir(dir)).filter((f) => f.endsWith(".js"));

const ruleCounts = (findings) => {
  const n = {};
  for (const f of findings) n[f.rule_id] = (n[f.rule_id] ?? 0) + 1;
  return n;
};

for (const [name, want] of CASES) {
  test(`${name}: the page gives the findings of expected.json and of the command-line tool`, async () => {
    const part = want.part ?? name;
    const s = want.settings ?? {};
    const r = await check(`${part}.step`, await step(part), s);
    assert.equal(r.ok, true, r.error);
    const c = r.check;
    const findings = c.report.findings;
    assert.deepEqual(ruleCounts(findings), want.rules);
    assert.ok(c.nominal_wall >= want.nominal_wall[0] && c.nominal_wall <= want.nominal_wall[1], String(c.nominal_wall));
    const flags = Object.entries({ process: "--process", material: "--material", texture_depth: "--texture", side_actions: "--side-action", pull: "--pull" }).flatMap(([k, flag]) => (s[k] === undefined ? [] : [flag, String(s[k])]));
    const line = JSON.parse(execFileSync(cli, ["check", join(data, "parts", `${part}.brep.json`), "--format", "json", ...flags], { encoding: "utf8" }));
    const same = (x) => x.report.findings.map((f) => [f.rule_id, f.severity]);
    assert.deepEqual(same(c), same(line));
    assert.deepEqual(c.marks.map((m) => m.faces), line.marks.map((m) => m.faces));
    // Each mark names faces of the mesh, and the cards of the list have their pictures and sources.
    const ids = new Set(r.faces.map((f) => f.id));
    for (const m of c.marks) for (const id of m.faces) assert.ok(ids.has(id), `face ${id}`);
    assert.equal(r.cards.length, findings.length);
    for (const card of buildCards(findings, c.marks)) {
      const look = r.cards[card.places[0].index];
      const rule = card.first.rule_id;
      assert.match(look.closeup, /^<svg [^>]*aria-label="Close-up of finding /, rule);
      assert.match(look.sketch, /^<svg [^>]*viewBox="0 0 240 150"/, rule);
      assert.doesNotMatch(look.closeup + look.sketch, /<script|href|<image|<foreignObject|style=/i, rule);
      assert.ok(look.sources.length >= 1, `sources of ${rule}`);
      assert.ok(card.first.why.text && card.first.suggestions.every((x) => x.fix && x.trade_off), rule);
    }
  });
}

// A binary STL of the faces of an answer: the file that a CAD program would write for the part.
function stlOf(faces, scale = 1) {
  const n = faces.reduce((s, f) => s + f.t.length / 3, 0);
  const view = new DataView(new ArrayBuffer(84 + n * 50));
  view.setUint32(80, n, true);
  let at = 84;
  for (const f of faces) {
    for (let i = 0; i < f.t.length; i += 3) {
      at += 12; // the normal: zero, readers take it from the corners
      for (let k = 0; k < 3; k += 1) for (let a = 0; a < 3; a += 1, at += 4) view.setFloat32(at, f.p[f.t[i + k] * 3 + a] * scale, true);
      at += 2;
    }
  }
  return new Uint8Array(view.buffer);
}

test("an STL of the undercut part gives the same findings, in mm and in inches", async () => {
  const want = Object.fromEntries(CASES).undercut.rules;
  const { faces } = await check("undercut.step", await step("undercut"));
  const mm = await check("undercut.STL", stlOf(faces));
  assert.equal(mm.ok, true, mm.error);
  assert.deepEqual(ruleCounts(mm.check.report.findings), want);
  const inch = await check("undercut.stl", stlOf(faces, 1 / 25.4), { stl_unit: "inch" });
  assert.equal(inch.ok, true, inch.error);
  assert.deepEqual(ruleCounts(inch.check.report.findings), want);
  assert.match(settings.summaryText(inch.check, inch.reader, true), /Read as inches/);
});

test("bad input gives an error answer, and the module keeps working after it", async () => {
  for (const name of ["bad.step", "bad.stl"]) {
    for (const bad of ["", "not a part", "ISO-10303-21;\nDATA;\n#1=(((;\n", "solid x\nfacet normal 0 0", "\u0000ÿ".repeat(1000)]) {
      const r = await check(name, new TextEncoder().encode(bad));
      assert.equal(r.ok, false, `${name}: ${bad.slice(0, 20)}`);
      assert.ok(r.error.length > 0);
    }
  }
  const { faces } = await check("clean.step", await step("clean"));
  const open = await check("open.stl", stlOf(faces.slice(1)));
  assert.equal(open.ok, false, "a mesh with a hole is refused");
  for (const bad of [{ process: "x" }, { material: "x" }, { pull: "+q" }, { texture_depth: -1 }, { stl_unit: "ft" }, { typo: 1 }]) {
    assert.equal((await check("clean.step", await step("clean"), bad)).ok, false, JSON.stringify(bad));
  }
  const big = await check("big.step", new Uint8Array(66 * 1024 * 1024));
  assert.deepEqual(big, { ok: false, error: "the file is larger than 64 MB" });
  const ok = await check("clean.step", await step("clean"));
  assert.deepEqual([ok.ok, ok.check.report.findings.length], [true, 0]);
  assert.ok(ok.check.checks.length >= 8, "what was checked is listed");
});

test("each process and material of the lists is taken by the checker", async () => {
  const choices = module.text("choices");
  assert.equal(choices.ok, true, choices.error);
  assert.equal(choices.processes[0].id, "injection");
  const bytes = await step("clean");
  for (const p of choices.processes) {
    assert.ok(p.materials.length > 0, p.id);
    for (const m of p.materials) {
      const r = await check("clean.step", bytes, { process: p.id, material: m.id });
      assert.equal(r.ok, true, `${p.id} ${m.id}: ${r.error}`);
    }
    const { selected } = settings.materialsOf(choices, p.id, "pp");
    assert.ok(p.materials.some((m) => m.id === selected), `${p.id}: ${selected}`);
  }
  assert.equal(settings.materialsOf(choices, "injection", "bronze").selected, "pp");
});

test("the page offers each language, and no language changes a finding (CamCraftLabs#1107)", async () => {
  const choices = module.text("choices");
  const tags = choices.languages.map((l) => l.id);
  assert.deepEqual([tags[0], tags.includes("de")], ["en", true]);
  assert.ok(tags.includes("nl"));
  // The list of the page has the languages of the module (CamCraftLabs#1676).
  const list = html.match(/<select id="language"[^>]*>([\s\S]*?)<\/select>/)[1];
  assert.deepEqual([...list.matchAll(/value="([^"]+)"/g)].map((m) => m[1]).sort(), [...tags].sort());
  assert.equal(settings.options({ process: "injection", material: "pp", pull: "+z", parting: "", texture: "", unit: "mm", language: "en" }).language, undefined);
  const same = (c) => [c.report.findings.map((f) => [f.rule_id, f.severity]), c.marks.map((m) => m.faces), c.rating.verdict, c.nominal_wall];
  const ids = (x) => x.processes.map((p) => [p.id, p.materials.map((m) => m.id)]);
  const texts = (c) => c.report.findings.map((f) => f.why.text);
  for (const language of tags.slice(1)) {
    const lists = await module.call("choices_in", "", { language }, new Uint8Array());
    assert.equal(lists.ok, true, lists.error);
    assert.deepEqual(ids(lists), ids(choices), language);
    assert.notDeepEqual(lists.processes.map((p) => p.name), choices.processes.map((p) => p.name), language);
    for (const [name, want] of CASES) {
      const bytes = await step(want.part ?? name);
      const english = (await check("a.step", bytes, want.settings ?? {})).check;
      const other = await check("a.step", bytes, { ...want.settings, language });
      assert.equal(other.ok, true, `${language} ${name}: ${other.error}`);
      assert.deepEqual(same(other.check), same(english), `${language} ${name}`);
      for (const [i, text] of texts(other.check).entries()) assert.notEqual(text, texts(english)[i], `${language} ${name}: ${text}`);
    }
  }
  assert.match((await check("a.step", await step("clean"), { language: "xx" })).error, /^language 'xx': use one of en, /);
});

test("the form fields become the options of the checker", async () => {
  const form = { process: "injection", material: "pp", pull: "+z", parting: " ", texture: "", unit: "mm" };
  assert.deepEqual(settings.options(form), { process: "injection", material: "pp", pull: "+z", stl_unit: "mm" });
  const o = settings.options({ ...form, parting: "0", texture: "0.05" });
  assert.deepEqual([o.parting, o.texture_depth], [0, 0.05]);
  assert.equal(settings.options({ ...form, cosmetic: " F0,F7 " }).cosmetic_faces, "F0,F7");
  assert.equal(settings.options({ ...form, cosmetic: " " }).cosmetic_faces, undefined);
  assert.throws(() => settings.options({ ...form, texture: "deep" }), /Texture depth: give a number in mm/);
  // Every value of the pull and unit lists is taken.
  const values = (id) => [...html.match(new RegExp(`<select id="${id}"[^>]*>([\\s\\S]*?)</select>`))[1].matchAll(/value="([^"]+)"/g)].map((m) => m[1]);
  assert.equal(values("pull").length, 6);
  const bytes = await step("clean");
  for (const pull of values("pull")) for (const unit of values("unit")) {
    const r = await check("clean.step", bytes, settings.options({ ...form, pull, unit }));
    assert.equal(r.ok, true, `${pull} ${unit}: ${r.error}`);
  }
});

// The page refuses the face lists that the checker refuses, and no other (CamCraftLabs#1703).
test("a wrong list of cosmetic faces is refused with the name of its field", async () => {
  const form = { process: "injection", material: "abs", pull: "+z", parting: "", texture: "", unit: "mm" };
  const bytes = await step("clean");
  for (const [cosmetic, right] of [["F0", true], ["0, f1", true], ["FF1", true], ["+1", true], ["x7", false], ["F0,", false], ["F0 F1", false], ["1.5", false], ["-1", false], ["F", false]]) {
    if (right) assert.equal(settings.options({ ...form, cosmetic }).cosmetic_faces, cosmetic);
    else assert.throws(() => settings.options({ ...form, cosmetic }), /^(Error: )?Cosmetic \(show\) faces: give face numbers, like F3,F7 or 3,7$/, cosmetic);
    const r = await check("clean.step", bytes, { material: "abs", cosmetic_faces: cosmetic });
    assert.equal(r.ok, right, `${cosmetic}: ${r.error}`);
    if (!right) assert.match(r.error, /^cosmetic faces: /);
  }
});

test("each injection press of the list is taken, as by mold check --machine (CamCraftLabs#972)", async () => {
  const choices = module.text("choices");
  const ids = choices.machines.map((m) => m.id);
  for (const id of ["buster-beagle-mk1", "buster-beagle-mk2", "buster-beagle-mk3", "emco-999"]) assert.ok(ids.includes(id), id);
  const form = { process: "injection", material: "pp", pull: "+z", parting: "", texture: "", unit: "mm" };
  assert.equal(settings.options({ ...form, machine: "emco-999" }).machine, "emco-999");
  assert.equal(settings.options({ ...form, machine: "" }).machine, undefined);
  assert.equal(settings.options({ ...form, process: "rotational", machine: "emco-999" }).machine, undefined);
  const bytes = await step("clean");
  for (const id of ids) {
    const r = await check("clean.step", bytes, settings.options({ ...form, machine: id }));
    assert.equal(r.ok, true, `${id}: ${r.error}`);
    assert.match(r.check.press.line, new RegExp(`\\(${id}\\)`));
    const line = JSON.parse(execFileSync(cli, ["check", join(data, "parts", "clean.brep.json"), "--format", "json", "--machine", id], { encoding: "utf8" }));
    const same = (x) => x.report.findings.map((f) => [f.rule_id, f.severity]);
    assert.deepEqual(same(r.check), same(line), id);
    assert.equal(r.check.rating.verdict, line.rating.verdict, id);
  }
  const reader = { kinds: { plane: 6 }, faces: 6, mm_per_unit: 1 };
  const withPress = (await check("clean.step", bytes, { machine: "buster-beagle-mk2" })).check;
  assert.match(settings.summaryText(withPress, reader, false), /On the Buster Beagle MK2 .* sprue and runner not counted\. The shot counts/);
});

test("the line under the count is in the language of the page (CamCraftLabs#1676)", async () => {
  const i18n = await built("i18n.js");
  const bytes = await readFile(join(data, "test-parts", "rounded_box.step"));
  const r = await check("rounded_box.step", bytes, { language: "de", machine: "buster-beagle-mk2" });
  assert.equal(r.ok, true, r.error);
  try {
    i18n.setWords("de", JSON.parse(await readFile(join(dir, "page-de.json"), "utf8")));
    const line = settings.summaryText(r.check, r.reader, false);
    for (const text of [r.check.parting_note, r.check.press.line.slice(1)]) assert.ok(line.includes(text), line);
    assert.doesNotMatch(line, /\b(Pull|parting plane|Nominal wall|Faces|Part size|counts)\b/, line);
    i18n.setWords("tr", {});
    const small = { ...r.check, press: { line: "iki plaka", notes: ["ısı"] } };
    assert.match(settings.summaryText(small, r.reader, false), /İki plaka\. Isı\./, "Turkish has two letters i");
  } finally {
    i18n.setWords("en", {});
  }
});

test("the page says why the parting plane was raised over a rounded lower edge (CamCraftLabs#971)", async () => {
  const bytes = await readFile(join(data, "test-parts", "rounded_box.step"));
  const raised = await check("rounded_box.step", bytes);
  assert.equal(raised.ok, true, raised.error);
  assert.match(settings.summaryText(raised.check, raised.reader, false), /parting plane at 2\.00 mm, .* raised from the part's lowest point at 0\.00 mm/);
  const given = await check("rounded_box.step", bytes, { parting: 2 });
  assert.doesNotMatch(settings.summaryText(given.check, given.reader, false), /raised/);
  assert.match(html, /id="parting-help"[^>]*>[^<]*top of a rounded or chamfered lower edge/);
});

test("the page reads STEP, STL and SolidCraft designs up to 64 MB (CamCraftLabs#430)", () => {
  const says = (name, size = 10) => files.notChecked({ name, size }, "Drop")?.text ?? null;
  for (const name of ["a.step", "a.STP", "a.stl", "A.STL", "a.sc", "a.SolidCraft"]) {
    assert.equal(says(name, 64 * 1024 * 1024), null, name);
    assert.equal(says(name, 64 * 1024 * 1024 + 1), `${name} is larger than 64 MB, the most this page reads. It was not read.`);
  }
  assert.equal(says("a.txt"), "a.txt is not a STEP or STL file or a SolidCraft design. Drop a file that ends in .step, .stp, .stl, .sc or .solidcraft.");
  assert.match(files.notChecked(undefined, "Choose").text, /^That was not a file\. Choose /);
  assert.match(html, /<input id="file" type="file" accept="\.step,\.stp,\.stl,\.sc,\.solidcraft">/);
  // The plugin is a tip, not a refusal.
  assert.match(html, /<p id="drop-hint"[^>]*>[^\n]*SolidCraft designs \(\.sc, \.solidcraft\)[^\n]* Tip: in SolidCraft, the <a href="#install">plugin<\/a>/);
});

test("a link gets a STEP, STL or design file, and is refused before any request like a dropped file (CamCraftLabs#429)", async () => {
  const { fetchPart } = await built("link.js");
  const asked = [];
  const pages = { "https://files.example/rib.step": await step("rib"), "https://files.example/box.STL": "solid box\nendsolid box\n", "https://files.example/a.sc": "PK" };
  const get = async (url) => {
    asked.push(url);
    if (!(url in pages)) throw new TypeError("Failed to fetch"); // what a browser gives for CORS and for no answer
    return new Response(pages[url]);
  };
  const open = (link) => fetchPart(link, files.notChecked, { get });
  const rib = await open("https://files.example/rib.step");
  assert.equal(rib.file.name, "rib.step");
  const r = await check(rib.file.name, new Uint8Array(await rib.file.arrayBuffer()));
  assert.deepEqual(ruleCounts(r.check.report.findings), Object.fromEntries(CASES).rib.rules, "the linked part is checked as the dropped one");
  assert.equal((await open("https://files.example/box.STL")).file.name, "box.STL");
  assert.equal((await open("https://files.example/a.sc")).file.name, "a.sc");
  asked.length = 0;
  assert.equal((await open("https://files.example/a.txt")).error, "a.txt is not a STEP or STL file or a SolidCraft design. Link to a file that ends in .step, .stp, .stl, .sc or .solidcraft.");
  assert.deepEqual(asked, [], "another file is refused before any request");
  assert.equal((await open("https://closed.example/a.stl")).error, "closed.example does not let this page read the file, or it did not answer. Download it, then drop it here.");
  const big = new Response(new Uint8Array(8), { headers: { "content-length": String(65 * 1024 * 1024) } });
  assert.match((await fetchPart("https://files.example/big.step", files.notChecked, { get: async () => big })).error, /^big\.step is larger than 64 MB/);
  // The link box is on the page, and the policy lets the browser ask another https site for the link only.
  assert.match(html, /<input id="link" type="url"[^>]*>\s*<button id="link-open" type="button" disabled>/);
  assert.match(html, /connect-src 'self' https:;/);
});

test("the page has each id once, and every id that its scripts name", async () => {
  const text = html.replace(/<!--[\s\S]*?-->/g, "");
  const ids = [...text.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
  assert.equal(new Set(ids).size, ids.length, `a repeated id in ${ids.join(" ")}`);
  const app = await readFile(join(dir, "app.js"), "utf8");
  for (const m of app.matchAll(/\$\("([^"]+)"\)/g)) assert.ok(ids.includes(m[1]), `#${m[1]} of app.js`);
  for (const m of text.matchAll(/(?:for|aria-describedby)="([^"]+)"|href="#([^"]+)"/g)) assert.ok(ids.includes(m[1] ?? m[2]), m[0]);
  // The "Install in SolidCraft" box links the plugin.
  assert.match(text, /<section id="install"[\s\S]*href="https:\/\/github\.com\/mkinney\/solidcraft-moldability"[\s\S]*<\/section>/);
  assert.match(text, /href="examples\/"/);
});

test("the build has every file that the page and its scripts ask for", async () => {
  const have = new Set(await readdir(dir));
  for (const m of html.matchAll(/(?:src|<link[^>]*href)="([^"]+)"/g)) assert.ok(have.has(m[1]), m[1]);
  for (const f of scripts) {
    const js = await readFile(join(dir, f), "utf8");
    for (const m of js.matchAll(/(?:from |fetch\()"(?:\.\/)?([^"]+)"/g)) assert.ok(have.has(m[1]), `${f}: ${m[1]}`);
  }
});

test("the page makes no request except to its own files and the link that the person gives", () => checkNoRequests(dir, { reader: "../machinability/design-reader/" }));
test("the page text has the clean-room, no-affiliation, advice and privacy notices", () => checkNotices(dir));
