// Tests of holdways.js and its use in app.js (CamCraftLabs#1084): the page shows the ways to hold
// each setup, with the reason and the thing to watch, in the words of the static page.
// Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/holdways.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { setupText, showHoldWays, wayText } from "./holdways.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const doc = { createElement: (tag) => ({ tag, textContent: "" }) };
const list = () => ({ hidden: false, lines: [], replaceChildren(...xs) { this.lines = xs; } });
const VISE = { id: "vise", name: "a vise", reason: "two parallel faces", watch: "the lift" };
const STEP = { id: "step_jaws", name: "step jaws", reason: "a low part", watch: "the tool" };

test("each setup shows its ways, best first, with reason and watch", () => {
  const ul = list();
  showHoldWays(doc, ul, {
    setup_plan: [{ side: "top" }, { side: "bottom" }, { side: "left" }],
    hold_ways: [[VISE, STEP], [], [STEP]],
  });
  assert.equal(ul.hidden, false);
  assert.deepEqual(ul.lines.map((l) => l.textContent), [
    "Setup top. How to hold it: a vise (two parallel faces; watch: the lift); or step jaws (a low part; watch: the tool).",
    "Setup left. How to hold it: step jaws (a low part; watch: the tool).",
  ]);
});

test("no way, or a result without them: the list is empty and hidden", () => {
  for (const a of [{ setup_plan: [{ side: "top" }], hold_ways: [[]] }, { setup_plan: [{ side: "top" }] }, null]) {
    const ul = list();
    showHoldWays(doc, ul, a);
    assert.equal(ul.hidden, true);
    assert.deepEqual(ul.lines, []);
  }
});

test("the words are those of the static page", () => {
  const catalog = read("../../machinability/src/text/en/g_to_r.rs");
  const has = (id, text) => assert.ok(catalog.includes(`("${id}", "${text}"),`), `${id}: ${text}`);
  has("holdways.way", wayText({ name: "{name}", reason: "{reason}", watch: "{watch}" }));
  has("holdways.line", setupText("top", [VISE]).replace("Setup top. ", "").replace(wayText(VISE), "{ways}"));
  has("holdways.or", "; or ");
});

test("the page has the list, fills it with each result and ships the module", () => {
  assert.match(read("./index.html"), /<p id="setups"><\/p>\n<ul id="hold-ways" class="hint" hidden><\/ul>/);
  assert.match(read("./app.js"), /showHoldWays\(document, \$\("hold-ways"\), a\);/);
  assert.match(read("./app.js"), /showHoldWays\(document, \$\("hold-ways"\), null\);/);
  assert.match(read("../build.sh"), /"\$here"\/web\/holdways\.js/);
});
