// Tests of the list of injection presses (CamCraftLabs#1672) on the built page and in the README of the
// plugin: every press of data/mold/machines is there with the numbers of its record, in both units, and
// what the page says that it checks is what the checker checks. The expected values are worked out here
// from the data again, not with the code of presses.py. Run by test.mjs, with its arguments.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import test from "node:test";

const dir = resolve(process.argv[2]);
const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const json = async (path) => JSON.parse(await readFile(join(root, path), "utf8"));
const folder = async (path) => Object.fromEntries(await Promise.all((await readdir(join(root, path))).filter((f) => f.endsWith(".json")).map(async (f) => [f.slice(0, -5), await json(join(path, f))])));

const machines = await folder("data/mold/machines");
const sources = await folder("data/mold/sources");
const html = await readFile(join(dir, "index.html"), "utf8");
const readme = await readFile(join(root, "release/solidcraft-moldability/repo/README.md"), "utf8");
const { sharedPress, withPress } = await import(pathToFileURL(join(dir, "presses.js")).href);
const { open } = await import(pathToFileURL(join(dir, "glue.js")).href);

const COLUMNS = ["Shot", "Clamp", "Largest mold", "Nozzle or sprue seat", "Source"];
const plain = (s) => s.replace(/<[^>]*>/g, "").replaceAll("&#x27;", "'").replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&").replace(/\s+/g, " ").trim();

// id -> {name, cells, more, html} of the page, and name -> {name, cells} of the README.
const onPage = new Map(
  [...html.matchAll(/<tbody id="press-([^"]+)"[\s\S]*?<\/tbody>/g)].map(([body, id]) => {
    const cells = Object.fromEntries([...body.matchAll(/<td[^>]*data-label="([^"]+)"[^>]*>([\s\S]*?)<\/td>/g)].map((m) => [m[1], plain(m[2])]));
    return [id, { name: plain(body.match(/class="press-name">([^<]*)</)[1]), cells, more: [...body.matchAll(/<li>([\s\S]*?)<\/li>/g)].map((m) => plain(m[1])), html: body }];
  }),
);
const table = readme.split(/<!-- \/?presses[^\n]*-->\n/)[1].trim().split("\n").map((l) => l.slice(2, -2).split(" | "));
const inReadme = new Map(table.slice(2).map(([name, ...cells]) => [name, { name, cells: Object.fromEntries(cells.map((c, i) => [COLUMNS[i], c])) }]));

const given = (v) => v && v.checked && !v.open;
const SIGN = { in: "in", mm: "mm", in3: "in³", cm3: "cm³", oz: "oz", g: "g", t: "t" };
const OTHER = { in: ["mm", 25.4], mm: ["in", 1 / 25.4], in3: ["cm³", 16.387064], cm3: ["in³", 1 / 16.387064], oz: ["g", 28.349523125], g: ["oz", 1 / 28.349523125] };
const numbersIn = (s) => [...s.matchAll(/\d+(?:\.\d+)?/g)].map((m) => Number(m[0]));

// The cell gives `values` in the unit of the record and, in brackets after it, in the other unit.
function hasSizes(cell, values, unit, at) {
  const [own, rest] = [cell.slice(0, cell.indexOf(` ${SIGN[unit]}`)), cell.slice(cell.indexOf(` ${SIGN[unit]}`))];
  assert.deepEqual(numbersIn(own).slice(-values.length), values, `${at}: ${cell}`);
  if (!OTHER[unit]) return;
  const [sign, factor] = OTHER[unit];
  const both = numbersIn(rest.match(new RegExp(`^ ${SIGN[unit]} \\(([^)]*) ${sign}\\)`))?.[1] ?? "");
  assert.equal(both.length, values.length, `${at}: both units in ${cell}`);
  values.forEach((v, i) => assert.ok(Math.abs(both[i] - v * factor) <= 0.0501, `${at}: ${v} ${unit} is not ${both[i]} ${sign}`));
}

function checkCells(cells, v, at) {
  assert.deepEqual(Object.keys(cells), COLUMNS, at);
  const { Shot: shot, Clamp: clamp, "Largest mold": mold, "Nozzle or sprue seat": nozzle, Source: source } = cells;
  if (given(v.shot)) hasSizes(shot, [v.shot.max], v.shot.unit, `${at} shot`);
  else assert.equal(shot, "not known", at);
  if (!given(v.clamp)) assert.equal(clamp, "not known", at);
  else if (v.clamp.unit) hasSizes(clamp, [v.clamp.max], v.clamp.unit, `${at} clamp`);
  // A condition of the record stands beside its number.
  if (given(v.clamp) && v.clamp.text) assert.ok(clamp.endsWith(v.clamp.text), `${at}: ${clamp}`);
  const mm = ["mold_plan_a", "mold_plan_b"].every((k) => given(v[k])) ? ["mold_plan_a", "mold_plan_b"] : ["mold_box_a", "mold_box_b", "mold_box_c"].filter((k) => given(v[k]));
  if (mm.length) hasSizes(mold, mm.map((k) => v[k].max), v[mm[0]].unit, `${at} mold`);
  else if (given(v.mold_height)) hasSizes(mold, [v.mold_height.max], v.mold_height.unit, `${at} height`);
  else assert.equal(mold, "not known", at);
  if (mm.length === 2) {
    const height = mold.slice(mold.indexOf("; height "));
    if (given(v.mold_stack)) hasSizes(height, [v.mold_stack.max], v.mold_stack.unit, `${at} height`);
    else assert.equal(height, "; height not known", at);
  }
  const seats = ["nozzle", "nozzle_radius", "sprue_seat", "barrel_thread", "orifice", "sprue"].filter((k) => given(v[k]));
  assert.equal(nozzle === "not known", seats.length === 0, `${at}: ${nozzle}`);
  const seat = v[seats[0]];
  if (seat?.unit) {
    const want = (seat.max ?? seat.min) * OTHER[seat.unit][1];
    assert.ok(numbersIn(nozzle).some((x) => Math.abs(x - want) <= 0.0501), `${at}: ${nozzle}`);
  }
  if (given(v.shot)) assert.ok(source.includes(sources[v.shot.src].cite.split(/, (?:https|no printed)/)[0]), `${at}: ${source}`);
}

test("every press of the data is on the page and in the README, with its numbers (CamCraftLabs#1672)", () => {
  assert.ok(Object.keys(machines).length > 0);
  assert.deepEqual([...onPage.keys()].sort(), Object.keys(machines).sort());
  assert.deepEqual([...inReadme.keys()].sort(), Object.values(machines).map((m) => m.name).sort());
  for (const [id, m] of Object.entries(machines)) {
    assert.equal(onPage.get(id).name, m.name);
    checkCells(onPage.get(id).cells, m.values, `page ${id}`);
    checkCells(inReadme.get(m.name).cells, m.values, `README ${id}`);
  }
  const names = [...onPage.values()].map((p) => p.name.toLowerCase());
  assert.deepEqual(names, [...names].sort(), "by name");
});

test("the README's list is the one that presses.py makes now", () => {
  execFileSync("python3", ["-I", join(root, "crates/moldability-web/presses.py"), "readme", "--check"]);
});

test("a source with an address is a link, and a value under More keeps its condition", () => {
  for (const [id, m] of Object.entries(machines)) {
    const { html: body, more } = onPage.get(id);
    for (const key of ["shot", "clamp", "mold_box_a", "mold_plan_a"]) {
      const v = m.values[key];
      if (!given(v)) continue;
      for (const [url] of sources[v.src].cite.matchAll(/https:\/\/[^\s,;)]+/g)) assert.ok(body.includes(`href="${url}" rel="noopener noreferrer"`), `${id}: ${url}`);
      assert.ok(more.some((l) => l.startsWith("Source: ") && l.includes(v.page)), `${id}: page ${v.page}`);
    }
    for (const [key, v] of Object.entries(m.values)) {
      if (!/^(clamp_nozzle|injection_pressure.*)$/.test(key) || !given(v)) continue;
      assert.ok(more.some((l) => l.includes(v.max.toLocaleString("en-US")) && (!v.text || l.endsWith(v.text))), `${id}: ${key}`);
    }
  }
});

test("what the page says that it checks on a press is what the checker checks", async () => {
  const module = await open(await readFile(join(dir, "moldability_web.wasm")));
  const bytes = await readFile(join(root, "data/mold/parts/clean.step"));
  for (const [id, press] of onPage) {
    const r = await module.call("check", "clean.step", { machine: id }, bytes);
    assert.equal(r.ok, true, `${id}: ${r.error}`);
    // Without a limit the checker gives a note that names no limit.
    const open_ = (rule) => r.check.report.findings.some((f) => f.rule_id === rule && f.severity === "note" && !f.why.limit);
    const yes = press.more.find((l) => l.startsWith("Checked on this press: ")) ?? "";
    const { shot_capacity_mm3: capacity } = r.check.press.fit;
    assert.equal(/\bshot\b/.test(yes), capacity !== null, `${id} shot: ${yes}`);
    if (capacity !== null) assert.ok(numbersIn(press.cells.Shot).some((x) => Math.abs(x - capacity / 1000) <= 0.0501), `${id}: ${press.cells.Shot}`);
    assert.equal(/\bclamp\b/.test(yes), !open_("MOLD-CLAMP"), `${id} clamp: ${yes}`);
    assert.equal(/\bmold size\b/.test(yes), !open_("MOLD-SIZE"), `${id} size: ${yes}`);
  }
});

test("the page and the README name the choice in SolidCraft as the plugin does", async () => {
  const en = await json("crates/moldability-plugin/locales/en.json");
  const field = en["field.machine"].split(" (")[0];
  const section = html.match(/<section id="presses">[\s\S]*?<\/section>/)[0];
  for (const word of [en["button.settings"], en["section.mold"], field]) {
    assert.ok(section.includes(`<strong>${word}</strong>`), word);
    assert.ok(readme.includes(`**${word}**`), word);
  }
  for (const text of [section, readme]) for (const n of ["new", "1671"]) assert.ok(text.includes(`https://github.com/mkinney/CamCraftLabs/issues/${n}`), n);
  // Near the top, and beside the dropdown.
  assert.ok(html.indexOf('href="#presses"') < html.indexOf('id="drop"'));
  assert.match(html, /<p id="machine-help"[^\n]*href="#presses"/);
});

test("the address of a press: read, set and taken out, with the rest of the address as it was", () => {
  assert.equal(sharedPress("?press=Buster-Beagle-MK3"), "buster-beagle-mk3");
  for (const none of ["", "?press=", "?url=https%3A%2F%2Fa.example%2Fb.step"]) assert.equal(sharedPress(none), null, none);
  const url = "?url=https%3A%2F%2Fa.example%2Fb%20c.step";
  assert.equal(withPress("", "emco-999"), "?press=emco-999");
  assert.equal(withPress(url, "emco-999"), `${url}&press=emco-999`);
  assert.equal(withPress(`${url}&press=emco-999`, "tormach"), `${url}&press=tormach`);
  assert.equal(withPress(`?press=emco-999&${url.slice(1)}`, ""), url);
  assert.equal(withPress("?press=emco-999", ""), "");
});
