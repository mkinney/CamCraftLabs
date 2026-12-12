// Tests of the "Apply fix" outcome text and of when a fix is offered (CamCraftLabs#334): a fix
// button only with its finding, the line of a done fix, and a refusal that names the radius tried
// and offers the one that fits. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/fixtext.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { FIX_RULE, doneText, hasFixFinding, refusal } from "./fixtext.js";
import { buildCards, fixPicks } from "./list.js";

const finding = (rule_id, measured = "0 mm") => ({ rule_id, severity: "costly", what: `${rule_id}: x`, why: { measured, limit: "3 mm" } });
const same = (a, b) => a.rule_id === b.rule_id && a.why.measured === b.why.measured;

test("the Round all button needs a sharp-corner finding in the report", () => {
  assert.equal(hasFixFinding([finding("MACH-UNDERCUT"), finding("MACH-DEEP-POCKET")]), false);
  assert.equal(hasFixFinding([]), false);
  assert.equal(hasFixFinding(undefined), false);
  assert.equal(hasFixFinding([finding("MACH-UNDERCUT"), finding(FIX_RULE)]), true);
});

test("no fix button on a card of another rule", () => {
  const list = [finding("MACH-UNDERCUT"), finding("MACH-THIN-WALL"), finding(FIX_RULE)];
  const cards = buildCards(list, list.map(() => ({ faces: [1] })));
  assert.deepEqual(fixPicks(cards[0], list, same), []);
  assert.deepEqual(fixPicks(cards[1], list, same), []);
  assert.deepEqual(fixPicks(cards[2], list, same), [{ text: "Apply fix: round this corner", pick: { findings: [3] } }]);
  // A page that can fix another rule passes it; then a sharp corner gets no button.
  assert.deepEqual(fixPicks(cards[2], list, same, "MACH-OTHER"), []);
});

test("the line of a done fix", () => {
  const o = { corners: 4, radius: 3.9000000000000004, gone: [1, 2, 3, 4] };
  assert.equal(doneText("pocket-fixed.step", o, 0), "pocket-fixed.step: 4 corners rounded with R3.9; 4 findings gone, 0 left.");
  assert.equal(doneText("p-fixed.step", { corners: 1, radius: 2, gone: [1] }, 1), "p-fixed.step: 1 corner rounded with R2; 1 finding gone, 1 left.");
});

test("a too-large radius names the radius tried and offers the one that fits", () => {
  const r = {
    ok: false,
    error: "corner at (1.00, 2.00, 3.00) mm: a wall is too short for this radius: R2.5 was tried; the largest radius that fits these corners is R1.95",
    radius_tried: 2.5,
    radius_fits: 1.95,
  };
  const info = refusal("vent.step", r);
  assert.equal(info.retry, 1.95);
  assert.match(info.text, /^Cannot apply the fix to vent\.step: .*R2\.5 was tried; .*R1\.95\. Nothing was changed\.$/);
  assert.match(info.next, /^Try again with R1\.95 /);
});

test("a refusal with no radius that fits, or for another reason, still gives a next step", () => {
  for (const r of [
    { ok: false, error: "a wall is too short for this radius: R1 was tried; no radius of 0.05 mm or more fits these corners", radius_tried: 1, radius_fits: null },
    { ok: false, error: "corner at (0.00, 0.00, 0.00) mm: the corner is not between two plane walls" },
  ]) {
    const info = refusal("x.step", r);
    assert.equal(info.retry, null, JSON.stringify(r));
    assert.match(info.text, /Nothing was changed\.$/);
    assert.match(info.next, /CAD program/);
  }
});
