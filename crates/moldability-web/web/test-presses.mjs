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
const SIGN = { in: "in", mm: "mm", in2: "in²", in3: "in³", cm3: "cm³", oz: "oz", g: "g", t: "t", psi: "psi", bar: "bar" };
const OTHER = { in: ["mm", 25.4], mm: ["in", 1 / 25.4], in2: ["cm²", 6.4516], in3: ["cm³", 16.387064], cm3: ["in³", 1 / 16.387064], oz: ["g", 28.349523125], g: ["oz", 1 / 28.349523125] };
const numbersIn = (s) => [...s.replace(/(\d),(?=\d{3})/g, "$1").matchAll(/\d+(?:\.\d+)?/g)].map((m) => Number(m[0]));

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

// `text` gives the value `v` of a record: its numbers in both units, and then its words, all of them. The
// words name each length in inches also in mm; words that have the number itself, as a fraction, stand alone.
function checkValue(text, v, at) {
  for (const [, top, bottom, mm] of text.matchAll(/(\d+(?:\.\d+)?)(?:\/(\d+))? in \(([\d.]+) mm\)/g)) {
    assert.ok(Math.abs((top / (bottom ?? 1)) * 25.4 - mm) <= 0.0501, `${at}: ${text}`);
  }
  const said = (s) => s.replace(/(\d in) \([\d.]+ mm\)/g, "$1").replace(/ \([a-z]+_[a-z_]+\)/g, "").replace(/ deg\b/g, "°").replaceAll("in3", "in³");
  const ends = [v.min, v.max].filter(Boolean);
  const start = text.match(/(\d+)\/(\d+) in\b/);
  if (start && v.text && said(text) === said(v.text)) return assert.deepEqual([start[1] / start[2]], ends, `${at}: ${text}`);
  if (!ends.length) return assert.equal(said(text), said(v.text), at);
  const number = v.text ? text.slice(0, text.indexOf("; ")) : text;
  assert.ok(SIGN[v.unit], `${at}: the unit ${v.unit}`);
  hasSizes(number, ends, v.unit, at);
  assert.equal(number.includes("at least "), !v.max, `${at}: ${text}`);
  if (v.text) assert.equal(said(text.slice(number.length + 2)), said(v.text), at);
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

// Where each field of a record stands. A field that is in none of these lists fails the test, so that a new
// one is put on the page or named here as left out.
const IN_TABLE = ["shot", "clamp", "mold_box_a", "mold_box_b", "mold_box_c", "mold_plan_a", "mold_plan_b", "mold_stack"];
const NOZZLE = { nozzle: "Nozzle", nozzle_radius: "Nozzle radius", sprue_seat: "Sprue seat", barrel_thread: "Barrel", orifice: "Nozzle opening", sprue: "Sprue" };
const UNDER_MORE = {
  shot_web: "Shot in another source", clamp_nozzle: "Clamp", air: "Air", projected_area: "Largest part area", parting_area: "Largest part area",
  mold_height: "Mold height", seat_depth: "Seat depth", mold_thread: "Mold thread", injection_pressure: "Injection pressure",
  injection_pressure_g55t: "Injection pressure", injection_pressure_g125t: "Injection pressure", ...NOZZLE,
};
const LEFT_OUT = new Set([
  "mold_envelope", "mold_envelope_small", // the words of the sizes in the table
  "seat_angle", "seat_none", // in the words of the seat and the sprue
  "air_protohaven", "injection_typical", "injection_typical_mhub", "heat", "drive", "piston", "frame", "table", "mounting", "alignment", "dowels", "blanks",
  "nozzle_gap", "seat_wear", "mold_taper", "mold_material", "metal_round_cavity", "epoxy_life", // not a limit that the list gives
]);

test("each field of a record is in the table, under More with its numbers, words and page, or named as left out", () => {
  let lines = 0;
  for (const [id, { values }] of Object.entries(machines)) {
    const { cells, more } = onPage.get(id);
    const left = more.filter((l) => !/^(Checked on this press|Not checked|Source): /.test(l));
    const cited = more.filter((l) => l.startsWith("Source: "));
    const inCell = Object.keys(NOZZLE).find((k) => given(values[k]));
    const sized = ["mold_box_a", "mold_plan_a"].some((k) => given(values[k]));
    for (const [key, v] of Object.entries(values)) {
      const at = `${id} ${key}`;
      assert.ok(IN_TABLE.includes(key) || key in UNDER_MORE || LEFT_OUT.has(key), `${at}: a new field; show it, or name it in LEFT_OUT`);
      if (!given(v) || LEFT_OUT.has(key)) continue;
      let label = { shot: "shot", clamp: "clamp" }[key] ?? "mold";
      if (key === inCell) {
        label = "nozzle";
        checkValue(cells["Nozzle or sprue seat"].replace(/^(radius|seat|opening|sprue) (?=at least|\d)/, ""), v, at);
      } else if (key === "shot" || key === "clamp") {
        checkValue(cells[key === "shot" ? "Shot" : "Clamp"], v, at);
      } else if (key in UNDER_MORE && (key !== "mold_height" || sized)) {
        if (key === "sprue_seat" && !v.unit) {
          assert.ok(given(values.seat_depth), `${at}: words only, so the seat's depth stands for it`);
          continue;
        }
        const name = UNDER_MORE[key];
        const i = left.findIndex((l) => l.startsWith(`${name}: `));
        assert.ok(i >= 0, `${at}: not under More`);
        checkValue(left.splice(i, 1)[0].slice(name.length + 2), v, at);
        lines += 1;
        label = name.toLowerCase();
      }
      const book = sources[v.src].cite.split(/, (?:https|no printed)/)[0];
      const ofPage = (part) => part.split(": ")[0].split(", ").includes(label) && part.endsWith(` ${v.page}`);
      assert.ok(cited.some((l) => l.includes(book) && l.slice(l.indexOf(book) + book.length).replace(/^[^]*? \((?=[a-z, ]+: )|\)$/g, "").split("; ").some(ofPage)), `${at}: page ${v.page} in ${cited.join(" | ")}`);
    }
    assert.deepEqual(left, [], `${id}: a line under More that no field gives`);
  }
  assert.ok(lines > 0);
});

test("a source with an address is a link", () => {
  for (const [id, m] of Object.entries(machines)) {
    const { html: body } = onPage.get(id);
    for (const key of ["shot", "clamp", "mold_box_a", "mold_plan_a"]) {
      const v = m.values[key];
      if (!given(v)) continue;
      for (const [url] of sources[v.src].cite.matchAll(/https:\/\/[^\s,;)]+/g)) assert.ok(body.includes(`href="${url}" rel="noopener noreferrer"`), `${id}: ${url}`);
    }
  }
});

test("each link that chooses a press has the name of the press for a screen reader, after its visible words", () => {
  for (const [id, { name, html: body }] of onPage) {
    const [, label, text] = body.match(/<a class="press-use"[^>]* aria-label="([^"]*)">([^<]*)</);
    assert.equal(plain(label), `${text}: ${name}`, id);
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
