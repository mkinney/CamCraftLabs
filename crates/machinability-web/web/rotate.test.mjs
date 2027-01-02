// Tests of rotate.js and its use on the page (CamCraftLabs#1642): the hint how to rotate the part comes
// after the first result, its button rotates the check and not the setting, and there is a way back.
// Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/rotate.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { buildCards, listed } from "./list.js";
import { createAsker, createRotate, wanted } from "./rotate.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const doc = { createElement: (tag) => ({ tag, textContent: "", addEventListener(_, f) { this.click = f; } }) };
const holder = () => ({ hidden: true, inside: [], replaceChildren(...xs) { this.inside = xs; } });
const result = (...severities) => ({
  analysis: { report: { findings: severities.map((severity) => ({ severity })) } },
  rotated: { now: "Checked with another side up: left.", back: "Back", trying: "Trying", none: "No way", failed: "Failed" },
});
const TOP = { directions: "top", material: "x" };
const LEFT = { ok: true, check: "Check it", rotate: { text: "Rotate the part: left side up.", directions: "-x", gone: [0, 2], gone_text: "Gone: 2." }, part: { score: 69, verdict: "costly, but possible; 1 setup: left" } };
const FILE = { name: "a.step", bytes: new Uint8Array(1) };

function page(answer) {
  const box = holder();
  const asked = [];
  const calls = { again: 0, stop: 0, gone: [], part: [] };
  const asker = { stop: () => calls.stop++, ask: async (...x) => (asked.push(x), answer) };
  const rotate = createRotate(doc, box, asker, () => calls.again++);
  const show = (r, opts) => rotate.show(FILE, r, opts, (list) => calls.gone.push(list), (part) => calls.part.push(part));
  return { box, asked, calls, rotate, show };
}

test("only a part that cannot be made from the top asks for the other sides", () => {
  assert.equal(wanted(result("costly", "will_fail"), TOP), true);
  assert.equal(wanted(result("unsafe"), {}), true);
  assert.equal(wanted(result("costly", "note"), TOP), false);
  assert.equal(wanted(result(), TOP), false);
  assert.equal(wanted(result("will_fail"), { directions: "6" }), false);
  // A face that could not be read: no side is known to help.
  const unread = result("will_fail");
  unread.analysis.unread = [3];
  assert.equal(wanted(unread, TOP), false);
});

test("the hint is the first line, with its button and the count of what goes away", async () => {
  const p = page(LEFT);
  await p.show(result("will_fail"), TOP);
  assert.deepEqual(p.asked, [["a.step", FILE.bytes, TOP]]);
  const [text, , button, gone] = p.box.inside;
  assert.deepEqual([text.tag, text.textContent, button.textContent, gone.textContent], ["strong", LEFT.rotate.text, "Check it", "Gone: 2."]);
  assert.equal(p.box.hidden, false);
  assert.deepEqual(p.calls.gone, [[], [0, 2]]);
  // The score and the verdict of the part come with it (CamCraftLabs#1644).
  assert.deepEqual(p.calls.part, [LEFT.part]);
});

test("the button rotates the check and leaves the setting; the way back is there; a new part starts from the top", async () => {
  const p = page(LEFT);
  await p.show(result("will_fail"), TOP);
  p.box.inside[2].click();
  assert.equal(p.calls.again, 1);
  const rotated = p.rotate.options(TOP);
  assert.deepEqual([rotated, TOP.directions], [{ directions: "-x", material: "x" }, "top"]);
  await p.show(result("costly"), rotated);
  assert.equal(p.asked.length, 1);
  assert.deepEqual([p.box.inside[0].textContent, p.box.inside[2].textContent], ["Checked with another side up: left.", "Back"]);
  p.box.inside[2].click();
  assert.equal(p.rotate.options(TOP), TOP);
  await p.show(result("will_fail"), TOP);
  p.box.inside[2].click();
  p.rotate.reset();
  assert.equal(p.rotate.options(TOP), TOP);
  assert.equal(p.box.hidden, true);
});

test("a refused check leaves the side of the result on the page", async () => {
  const p = page(LEFT);
  await p.show(result("will_fail"), TOP);
  p.box.inside[2].click();
  p.rotate.stay();
  assert.equal(p.rotate.options(TOP), TOP);
  p.box.inside[2].click();
  const rotated = p.rotate.options(TOP);
  await p.show(result("costly"), rotated);
  p.box.inside[2].click();
  p.rotate.stay();
  assert.deepEqual(p.rotate.options(TOP), rotated);
});

test("another choice of tool directions wins over the button", async () => {
  const p = page(LEFT);
  await p.show(result("will_fail"), TOP);
  p.box.inside[2].click();
  assert.deepEqual(p.rotate.options({ directions: "6" }), { directions: "6" });
  assert.equal(p.rotate.options(TOP), TOP);
});

test("a line stands at once while the other sides are tried, and the hint takes its place", async () => {
  let answer = null;
  const box = holder();
  const asker = { stop() {}, ask: () => new Promise((done) => (answer = done)) };
  const rotate = createRotate(doc, box, asker, () => {});
  const shown = rotate.show(FILE, result("will_fail"), TOP, () => {}, () => {});
  assert.deepEqual([box.hidden, box.inside.map((x) => x.textContent)], [false, ["Trying"]]);
  answer(LEFT);
  await shown;
  assert.equal(box.inside[0].textContent, LEFT.rotate.text);
  // Not for a part that is right from the top.
  await rotate.show(FILE, result("costly"), TOP, () => {});
  assert.equal(box.hidden, true);
});

test("no way up helps: the text without a button; no hint and no answer: a plain word", async () => {
  const none = page({ ok: true, check: "Check it", rotate: { text: "No single way up helps.", directions: "", gone: [] } });
  await none.show(result("will_fail"), TOP);
  assert.deepEqual(none.box.inside.map((x) => x.textContent), ["No single way up helps."]);
  assert.deepEqual(none.calls.gone, [[]]);
  for (const [answer, words] of [[{ ok: true, rotate: null }, "No way"], [{ ok: false, error: "x" }, "Failed"]]) {
    const p = page(answer);
    await p.show(result("will_fail"), TOP);
    assert.deepEqual([p.box.hidden, p.box.inside.map((x) => x.textContent)], [false, [words]]);
    assert.deepEqual(p.calls.gone, [[]]);
  }
});

test("a newer question ends the one that runs, and its late answer does not count", async () => {
  const made = [];
  const asker = createAsker(() => {
    const w = { ended: 0, terminate() { this.ended += 1; }, postMessage(x) { this.got = x; } };
    made.push(w);
    return w;
  });
  let first = null;
  asker.ask("a", 1, {}).then((x) => (first = x));
  const second = asker.ask("b", 2, {});
  assert.equal(made[0].ended, 1);
  made[0].onmessage({ data: { ok: true, rotate: "old" } });
  made[1].onmessage({ data: { ok: true, rotate: "new" } });
  assert.deepEqual(await second, { ok: true, rotate: "new" });
  assert.equal(first, null);
  assert.deepEqual([made[1].ended, made[1].got], [1, { name: "b", bytes: 2, options: {} }]);
  const third = asker.ask("c", 3, {});
  made[2].onerror({});
  assert.equal((await third).ok, false);
});

test("a card goes only when all its places go, and the places keep their numbers", () => {
  const f = ["a", "a", "b", "b"].map((rule_id) => ({ rule_id, severity: "will_fail" }));
  const marks = [0, 0, 1, 1].map((group) => ({ group, faces: [] }));
  const left = listed(buildCards(f, marks), [0, 1, 2]);
  assert.deepEqual(left.map((c) => c.places.map((p) => p.index)), [[2, 3]]);
  assert.equal(listed(buildCards(f, marks), []).length, 2);
});

test("the words for a part without problems do not stand when all findings go away", () => {
  const js = read("./findings.js");
  assert.match(js, /if \(list\.length === 0 && empty\) ui\.list\.append\(empty\)/);
});

test("the page has the box at the top of the result and ships both modules", () => {
  const html = read("./index.html");
  const at = (id) => html.indexOf(`id="${id}"`);
  assert.ok(at("status") < at("rotate") && at("rotate") < at("score-value"));
  assert.match(read("../build.sh"), /"\$here"\/web\/rotate\.js "\$here"\/web\/rotate-worker\.js/);
});
