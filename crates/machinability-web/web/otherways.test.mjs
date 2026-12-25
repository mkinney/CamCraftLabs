// Tests of otherways.js and its use on the page (CamCraftLabs#1296): another way to make the part
// stands above the findings, and the boxes of the settings are the words that the checker takes.
// Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/otherways.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { RESULT_IDS } from "./language.js";
import { OWN, ownWords, showOtherWays } from "./otherways.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const doc = { createElement: (tag) => ({ tag, textContent: "", inside: [], append(...xs) { this.inside.push(...xs); } }) };
const holder = () => ({ hidden: false, inside: null, replaceChildren(...xs) { this.inside = xs; } });

test("a heading and one paragraph for each way, what to do in bold", () => {
  const box = holder();
  const ways = [{ what: "Bend it.", rest: "It springs back." }, { what: "Chips: 87%.", rest: "Less above." }];
  showOtherWays(doc, box, { other_ways: { heading: "Another way", ways } });
  assert.equal(box.hidden, false);
  const [h, a, b] = box.inside;
  assert.deepEqual([h.tag, h.textContent, a.tag, b.tag], ["h3", "Another way", "p", "p"]);
  assert.deepEqual([a.inside[0].tag, a.inside[0].textContent, a.inside[1]], ["strong", "Bend it.", " It springs back."]);
});

test("no way, or no result: the box is empty and hidden", () => {
  for (const r of [{ other_ways: { heading: "Another way", ways: [] } }, {}, null]) {
    const box = holder();
    showOtherWays(doc, box, r);
    assert.equal(box.hidden, true);
    assert.deepEqual(box.inside, []);
  }
});

test("the boxes are the words of the checker, and only a ticked one is sent", () => {
  const list = read("../../machinability/src/other_ways/mod.rs").match(/pub const OWN: \[&str; \d+\] = \[([^\]]+)\]/)[1];
  assert.deepEqual([...list.matchAll(/"(\w+)"/g)].map((m) => m[1]), OWN);
  const ids = [...read("./index.html").matchAll(/<input id="own-(\w+)" type="checkbox">/g)].map((m) => m[1]);
  assert.deepEqual(ids, OWN);
  assert.deepEqual(ownWords((id) => ({ checked: id === "own-saw" || id === "own-lathe" })), ["lathe", "saw"]);
});

test("the page has the box under the score and above the findings, and ships the module", () => {
  const html = read("./index.html");
  const at = (id) => html.indexOf(`id="${id}"`);
  assert.ok(at("score-value") < at("other-ways") && at("other-ways") < at("setups") && at("setups") < at("findings"));
  assert.match(read("./app.js"), /showOtherWays\(document, \$\("other-ways"\), r\);/);
  assert.match(read("./app.js"), /showOtherWays\(document, \$\("other-ways"\), null\);/);
  assert.match(read("../build.sh"), /"\$here"\/web\/otherways\.js/);
  assert.ok(RESULT_IDS.includes("other-ways"));
});
