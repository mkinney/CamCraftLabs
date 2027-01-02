// The state of the findings list of machinability web (CamCraftLabs#268), without the page: cards,
// the kind filter, the face colours of the shown kinds and the up/down step. Original code; no DOM
// here, so Node tests it directly (list.test.mjs).

import { t, tn } from "./i18n.js";

// The kinds of finding, worst first, as in the legend.
export const KINDS = ["unsafe", "will_fail", "costly", "note"];
const RANK = { note: 1, costly: 2, will_fail: 3, unsafe: 4 };

export const worse = (a, b) => ((RANK[b] ?? 0) > (RANK[a] ?? 0) ? b : a);

// One card for each finding, or one card for each group of findings (#263: findings of one problem
// share a group id). The group id is read from the mark (`marks[i].group`, the index into
// `Analysis::groups` in #279), else from the finding (`findings[i].group`).
// A card: {kind, first (the finding shown), places: [{index, faces}], faces}.
// `faces` is every face of the card; a place is one finding with its own faces.
export function buildCards(findings, marks) {
  const cards = [];
  const byGroup = new Map();
  findings.forEach((f, index) => {
    const faces = marks[index]?.faces ?? [];
    const key = marks[index]?.group ?? f.group ?? null;
    let card = key === null ? undefined : byGroup.get(key);
    if (!card) {
      card = { kind: f.severity, first: f, places: [], faces: [] };
      cards.push(card);
      if (key !== null) byGroup.set(key, card);
    }
    card.kind = worse(card.kind, f.severity);
    card.places.push({ index, faces });
    for (const id of faces) if (!card.faces.includes(id)) card.faces.push(id);
  });
  return cards;
}

// How many places a card has, and a title with what it says.
export const placesText = (n) => tn(n, "{n} place", "{n} places");
export const pair = (title, text) => t("{title}: {text}", { title, text });

// The cards without those whose places are all in `gone`, finding numbers from 0: the findings that a
// rotated part does not have (CamCraftLabs#1642). The numbers of the places stay.
export const listed = (cards, gone) => cards.filter((c) => !c.places.every((p) => gone.includes(p.index)));

// The `what` line of a card: a group (CamCraftLabs#263) gives its title (the text of `what` before
// ": ") and its count, not the place of its first finding.
export function cardWhat(card) {
  const f = card.first;
  if (card.places.length < 2) return f.what;
  const i = f.what.indexOf(": ");
  return pair(i < 0 ? f.what : f.what.slice(0, i), placesText(card.places.length));
}

// The place of one finding of a group: where it is, and what differs from the other places (the
// text of `what` after its title).
export function placeText(f) {
  const i = f.what.indexOf(": ");
  const what = i < 0 ? "" : f.what.slice(i + 2);
  const where = f.location?.detail ?? "";
  return where && what ? pair(where, what) : where || what;
}

// The "Apply fix" buttons of a card (CamCraftLabs#264): [{text, pick}], where `pick` is the fix
// request part of src/fixweb.rs (finding numbers from 1, or `like`: every finding like that one).
// `same(a, b)`: the two findings are one problem (the same rule, measured value and limit).
// `rule`: the rule the page can fix; a card of any other rule gets no button (CamCraftLabs#334).
export function fixPicks(card, findings, same, rule = "MACH-SHARP-CORNER") {
  if (card.first?.rule_id !== rule) return [];
  const numbers = card.places.map((p) => p.index + 1);
  const out = [{ text: tn(numbers.length, "Apply fix: round this corner", "Apply fix: round these {n} corners"), pick: { findings: numbers } }];
  const like = findings.filter((f) => same(f, card.first)).length;
  if (like > numbers.length) out.push({ text: t("Round all {n} corners like this", { n: like }), pick: { like: numbers[0] } });
  return out;
}

// Points off as a whole number when they are whole ("8", "50"), else with one decimal ("31.3"),
// the same as the CLI (crates/machinability/src/table.rs, CamCraftLabs#282).
export function points(p) {
  // Rounded at the tenth first, as the CLI does, so that both show the same number.
  const s = (Math.round(p * 10) / 10).toFixed(1);
  if (!s.endsWith(".0")) return s;
  return s === "-0.0" ? "0" : s.slice(0, -2);
}

// The Total row of the score table: {problems, findings, points, text}; past 100 points the score
// stops at 0, and the text says "(capped at 100)".
export const CAP = 100;
export function total(deductions) {
  const problems = deductions.reduce((n, d) => n + (d.problems ?? 0), 0);
  const findings = deductions.reduce((n, d) => n + d.count, 0);
  const sum = deductions.reduce((n, d) => n + d.points, 0);
  return { problems, findings, points: sum, text: sum > CAP ? `${points(sum)} ${t("(capped at {cap})", { cap: CAP })}` : points(sum) };
}

// The index of the first card of a rule (the score table links to it), or -1.
export const firstCard = (cards, rule) => cards.findIndex((c) => c.first.rule_id === rule);

// The hole and radius fixes of a card (CamCraftLabs#312), as text lines: the page does not change
// holes or radii in a STEP file, so it says what each fix of the SolidCraft plugin would do on the
// card's first finding, or why it cannot. `offers` is the answer's `fixes` ({finding (from 1),
// title, ok, text}). An empty list when the card's rule has none.
export function fixTexts(card, offers) {
  const n = (card.places[0]?.index ?? -1) + 1;
  return (offers ?? []).filter((o) => o.finding === n).map((o) => (o.ok ? t("{title}: {text}.", o) : t("{title}: not here ({text}).", o)));
}

// The number of cards of each kind, for the legend: {unsafe: n, will_fail: n, costly: n, note: n}.
export function counts(cards) {
  const n = Object.fromEntries(KINDS.map((k) => [k, 0]));
  for (const c of cards) n[c.kind] = (n[c.kind] ?? 0) + 1;
  return n;
}

// Face id -> kind, for the cards of the shown kinds; a face takes its worst shown kind.
export function faceKinds(cards, shown) {
  const out = new Map();
  for (const c of cards) {
    if (!shown.has(c.kind)) continue;
    for (const id of c.faces) out.set(id, worse(out.get(id), c.kind));
  }
  return out;
}

// The index of the card that up (delta -1) or down (+1) goes to from `from`, among the shown cards.
// From nothing (-1), down goes to the first shown card and up to the last. Stays at the end.
export function step(cards, shown, from, delta) {
  const visible = [];
  cards.forEach((c, i) => shown.has(c.kind) && visible.push(i));
  if (visible.length === 0) return -1;
  const at = visible.indexOf(from);
  if (at < 0) return delta > 0 ? visible[0] : visible[visible.length - 1];
  return visible[Math.max(0, Math.min(visible.length - 1, at + delta))];
}
