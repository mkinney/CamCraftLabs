// Tests of the top of index.html (CamCraftLabs#330): the short lead, examples line and privacy box,
// the drop box title and its short hint with the rest behind "More", "STEP" at most twice above the
// settings, and a file input that takes only what the page reads: STEP files and SolidCraft designs,
// with the plugin as a tip (CamCraftLabs#430). Original code; Node 20
// or later, no packages. The text in light and dark and the layout are checked in headless Chrome
// (theme-test.mjs, smoke-intro.mjs).
// Usage: node --test crates/machinability-web/web/intro.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { ACCEPT } from "./files.js";

const html = readFileSync(new URL("./index.html", import.meta.url), "utf8").replace(/<!--[\s\S]*?-->/g, "");
// The visible text of some HTML: no tags, entities of this page decoded, spaces collapsed.
const text = (h) =>
  h
    .replace(/<[^>]+>/g, " ")
    .replace(/&amp;/g, "&")
    .replace(/\s+/g, " ")
    .replace(/ ([.,:;)])/g, "$1")
    .trim();
const inner = (re) => {
  const m = html.match(re);
  assert.ok(m, `index.html has ${re}`);
  return text(m[1]);
};
// Everything of <body> above the settings.
const top = html.slice(html.indexOf("<body>"), html.indexOf('<div class="settings">'));

test('the page says "STEP" at most twice above the settings', () => {
  assert.ok(top.length > 0 && html.indexOf("<body>") < html.indexOf('<div class="settings">'));
  const n = (text(top).match(/STEP/g) ?? []).length;
  assert.ok(n >= 1 && n <= 2, `"STEP" ${n} times above the settings: ${text(top)}`);
});

test("the lead, the examples line and the privacy box are the short ones", () => {
  assert.equal(
    inner(/<p class="lead">([\s\S]*?)<\/p>/),
    "Drop a STEP file or a SolidCraft design of a part to see how easy it is to make on a mill: a score, each problem with its reason and fixes, and the problem faces marked in 3D.",
  );
  // The page rates 4-axis and 3+2 too, so "a mill", not "a 3-axis mill".
  assert.doesNotMatch(inner(/<p class="lead">([\s\S]*?)<\/p>/), /3-axis/);
  assert.equal(inner(/<p class="examples">([\s\S]*?)<\/p>/), "Not sure? See the example reports of the SolidCraft test parts.");
  assert.match(html, /<p class="examples">Not sure\? See the <a href="examples\/">example reports of the SolidCraft test parts<\/a>\.<\/p>/);
  assert.equal(
    inner(/<p class="privacy">([\s\S]*?)<\/p>/),
    "Your file stays on your computer. Everything runs in this page. Nothing is uploaded; no tracking, no cookies.",
  );
  assert.doesNotMatch(top, /WebAssembly/);
});

test("the drop box has the short title, and a hint with the plugin as a tip; the rest is behind More", () => {
  assert.equal(inner(/<label for="file">([\s\S]*?)<\/label>/), "Drop a file anywhere on this page, or choose one");
  const hint = inner(/<p id="drop-hint"[^>]*>([\s\S]*?)<\/p>/);
  // text() drops the space before a dot, so ", .stp" reads ",.stp" here.
  assert.equal(
    hint,
    "STEP files (.step,.stp) and SolidCraft designs (.sc,.solidcraft). Tip: in SolidCraft, the plugin keeps the parameters and can apply fixes as real features.",
  );
  // A tip, not a refusal (CamCraftLabs#430).
  assert.doesNotMatch(hint, /only|cannot|not read/i);
  assert.match(html, /<p id="drop-hint"[^>]*>[^<]*<a href="https:\/\/github\.com\/mkinney\/CamCraftLabs\/blob\/main\/docs\/machinability-plugin\.md" rel="noopener noreferrer">plugin<\/a>/);
  // "More" is a closed <details> in the drop box, after the hint, with the rest of the old note.
  const more = html.match(/<details id="sc-more"( open)?[^>]*><summary>More<\/summary>([\s\S]*?)<\/details>/);
  assert.ok(more, "a More box");
  assert.equal(more[1], undefined, "More is closed at first");
  assert.ok(html.indexOf('id="drop-hint"') < html.indexOf('id="sc-more"'));
  const rest = text(more[2]);
  for (const part of ["keeps its parameters", "rounding sharp corners", "dead shape", "may be refused", "Coming: thread and hole data"]) {
    assert.ok(rest.includes(part), `More has "${part}": ${rest}`);
  }
  const box = html.match(/<div id="drop" class="drop">([\s\S]*?)<\/div>/)[1];
  assert.ok(box.includes('id="sc-more"'), "More is in the drop box");
});

test("the file chooser takes only what the page reads", () => {
  const input = html.match(/<input id="file"[^>]*>/);
  assert.ok(input, "the file input");
  assert.equal(input[0].match(/\saccept="([^"]*)"/)?.[1], ACCEPT);
  assert.equal(ACCEPT, ".step,.stp,.sc,.solidcraft");
});

// CamCraftLabs#430: a STEP user downloads nothing of the design reader. Only a dynamic import in
// design-file.js names it, in the function that the first design calls (design-step.test.mjs); no page
// or script links it. The same on the moldability page, with this page's reader.
test("the design reader is loaded by a dropped design only", () => {
  const read = (name) => readFileSync(new URL(name, import.meta.url), "utf8");
  for (const [web, address] of [["./", "./design-reader/design.js"], ["../../moldability-web/web/", "../machinability/design-reader/design.js"]]) {
    for (const f of ["index.html", "app.js"]) assert.doesNotMatch(read(web + f), /design-reader/, web + f);
    const code = read(`${web}design-file.js`).replace(/^\/\/.*$/gm, "");
    assert.deepEqual([...code.matchAll(/"([^"]*design-reader[^"]*)"/g)].map((m) => m[1]), [address]);
    assert.ok(code.includes(`export const designToStep = createToStep(() => import("${address}"));`), web);
  }
});
