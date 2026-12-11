// Tests of the findings list state (CamCraftLabs#268): cards, grouped findings (#263), the kind
// filter, the face colours of the shown kinds and the up/down step. Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/list.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { KINDS, buildCards, cardWhat, counts, faceKinds, fixPicks, fixTexts, placeText, step } from "./list.js";

// The hole and radius fixes as text on a card (CamCraftLabs#312): only the card's first finding's,
// what each would do or why not.
test("a card lists the hole fixes of its first finding as text", () => {
  const offers = [
    { finding: 2, title: "Drill-point bottom (118 deg)", ok: true, text: "D3.00 hole: flat bottom made a 118 deg drill point (0.90 mm deep)" },
    { finding: 2, title: "Make it a through hole", ok: false, text: "finding 2: the floor is 15.00 mm from the other side" },
    { finding: 3, title: "Shorten the hole", ok: true, text: "x" },
  ];
  const card = { places: [{ index: 1, faces: [] }] };
  assert.deepEqual(fixTexts(card, offers), [
    "Drill-point bottom (118 deg): D3.00 hole: flat bottom made a 118 deg drill point (0.90 mm deep).",
    "Make it a through hole: not here (finding 2: the floor is 15.00 mm from the other side).",
  ]);
  assert.deepEqual(fixTexts({ places: [{ index: 0, faces: [] }] }, offers), []);
  assert.deepEqual(fixTexts(card, undefined), []);
});

const f = (severity, extra = {}) => ({ rule_id: "MACH-X", severity, what: "w", why: { text: "y" }, ...extra });
const m = (...faces) => ({ faces });
const all = () => new Set(KINDS);

test("one card for each finding without a group", () => {
  const cards = buildCards([f("costly"), f("note"), f("costly")], [m(1), m(2), m(3, 4)]);
  assert.deepEqual(cards.map((c) => c.kind), ["costly", "note", "costly"]);
  assert.deepEqual(cards.map((c) => c.faces), [[1], [2], [3, 4]]);
  assert.deepEqual(counts(cards), { unsafe: 0, will_fail: 0, costly: 2, note: 1 });
});

test("a group card says its title and count; each place says where it is (#263)", () => {
  const corner = (n) =>
    f("will_fail", { rule_id: "MACH-SHARP-CORNER", what: `Sharp inside corner: edge ${n}`, location: { detail: `faces ${n} and ${n + 1}` } });
  const cards = buildCards([corner(1), corner(3), corner(5)], [{ faces: [1, 2], group: 0 }, { faces: [3, 4], group: 0 }, { faces: [5, 6], group: 0 }]);
  assert.equal(cards.length, 1);
  assert.equal(cardWhat(cards[0]), "Sharp inside corner: 3 places");
  assert.equal(placeText(cards[0].first), "faces 1 and 2: edge 1");
  const one = buildCards([corner(7)], [m(7, 8)]);
  assert.equal(cardWhat(one[0]), "Sharp inside corner: edge 7");
  assert.equal(placeText(f("note", { what: "no title" })), "");
  assert.equal(placeText(f("note", { what: "T: only what" })), "only what");
});

test("findings with one group id make one card with every place and every face", () => {
  const list = [f("costly", { group: "g1" }), f("note"), f("costly", { group: "g1" }), f("costly", { group: "g1" })];
  const cards = buildCards(list, [m(1, 2), m(9), m(2, 3), m(4)]);
  assert.equal(cards.length, 2);
  assert.deepEqual(cards[0].places.map((p) => p.index), [0, 2, 3]);
  assert.deepEqual(cards[0].places.map((p) => p.faces), [[1, 2], [2, 3], [4]]);
  assert.deepEqual(cards[0].faces, [1, 2, 3, 4]);
  assert.equal(cards[0].first, list[0]);
  // The legend counts cards: a group of three places is one costly card.
  assert.deepEqual(counts(cards), { unsafe: 0, will_fail: 0, costly: 1, note: 1 });
  // Up and down step over the group as one card.
  assert.equal(step(cards, all(), 0, 1), 1);
});

test("a group takes the worst kind of its findings; group id 0 is a group", () => {
  const cards = buildCards([f("note", { group: 0 }), f("will_fail", { group: 0 })], [m(1), m(2)]);
  assert.equal(cards.length, 1);
  assert.equal(cards[0].kind, "will_fail");
});

test("the group on the mark (#279's shape) makes one card; singletons keep their own group", () => {
  // As #279 emits: no `group` on the findings; each mark has `group`, the index into
  // `Analysis::groups`, and a finding alone in its problem has a group index of its own.
  const list = [f("costly"), f("costly"), f("will_fail"), f("costly"), f("costly")];
  const g = (group, ...faces) => ({ faces, group });
  const cards = buildCards(list, [g(0, 1), g(0, 2), g(1, 9), g(0, 3), g(0, 4)]);
  assert.equal(cards.length, 2);
  assert.deepEqual(cards[0].places.map((p) => p.index), [0, 1, 3, 4]);
  assert.deepEqual(cards[0].faces, [1, 2, 3, 4]);
  assert.equal(cards[1].kind, "will_fail");
  assert.deepEqual(cards[1].places.map((p) => p.index), [2]);
  assert.deepEqual(counts(cards), { unsafe: 0, will_fail: 1, costly: 1, note: 0 });
});

test("missing marks give a card with no face", () => {
  const cards = buildCards([f("unsafe")], []);
  assert.deepEqual(cards[0].faces, []);
});

test("face colours: each face takes its worst shown kind; a kind that is off gives no colour", () => {
  const cards = buildCards([f("costly"), f("unsafe"), f("note")], [m(1, 2), m(2), m(3)]);
  assert.deepEqual([...faceKinds(cards, all())].sort(), [[1, "costly"], [2, "unsafe"], [3, "note"]]);
  const noUnsafe = new Set(["will_fail", "costly", "note"]);
  assert.deepEqual([...faceKinds(cards, noUnsafe)].sort(), [[1, "costly"], [2, "costly"], [3, "note"]]);
  assert.deepEqual([...faceKinds(cards, new Set(["note"]))], [[3, "note"]]);
  assert.equal(faceKinds(cards, new Set()).size, 0);
});

test("up and down move between the shown cards only and stop at the ends", () => {
  const cards = buildCards([f("costly"), f("note"), f("costly"), f("note")], [m(1), m(2), m(3), m(4)]);
  assert.equal(step(cards, all(), -1, 1), 0);
  assert.equal(step(cards, all(), -1, -1), 3);
  assert.equal(step(cards, all(), 0, 1), 1);
  assert.equal(step(cards, all(), 3, 1), 3);
  assert.equal(step(cards, all(), 0, -1), 0);
  const costly = new Set(["costly"]);
  assert.equal(step(cards, costly, 0, 1), 2);
  assert.equal(step(cards, costly, 2, -1), 0);
  // From a card that is now hidden: down goes to the first shown card.
  assert.equal(step(cards, costly, 1, 1), 0);
  assert.equal(step(cards, new Set(), 0, 1), -1);
  assert.equal(step([], all(), -1, 1), -1);
});

// "Apply fix" (CamCraftLabs#264) on the cards: the finding numbers a card's buttons send.
test("fix buttons of a card send its own finding numbers, and 'like' only when more findings match", () => {
  const corner = (measured, extra = {}) => f("costly", { rule_id: "MACH-SHARP-CORNER", why: { text: "y", measured }, ...extra });
  const same = (a, b) => a.rule_id === b.rule_id && a.why.measured === b.why.measured;
  // Four alike corners, one card each (no group): as before the merge, "this corner" and "all 4 like this".
  const list = [corner("r0"), corner("r0"), f("note"), corner("r0"), corner("r0")];
  const cards = buildCards(list, list.map((_, i) => m(i)));
  assert.deepEqual(fixPicks(cards[1], list, same), [
    { text: "Apply fix: round this corner", pick: { findings: [2] } },
    { text: "Round all 4 corners like this", pick: { like: 2 } },
  ]);
  // A lone corner gets no "like" button.
  const lone = [corner("r0"), corner("r1")];
  assert.equal(fixPicks(buildCards(lone, [m(1), m(2)])[1], lone, same).length, 1);
  // A group card (#279: group on the mark) rounds all its places; no "like" when the group is all of them.
  const marks = list.map((x, i) => ({ faces: [i], group: x.rule_id === "MACH-SHARP-CORNER" ? 0 : 1 }));
  const grouped = buildCards(list, marks);
  assert.deepEqual(fixPicks(grouped[0], list, same), [{ text: "Apply fix: round these 4 corners", pick: { findings: [1, 2, 4, 5] } }]);
});
