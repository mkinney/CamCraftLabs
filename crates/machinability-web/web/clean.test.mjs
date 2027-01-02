// Tests of clean.js and its use in app.js (CamCraftLabs#337): a part with no findings shows just
// "No problems found.", the checks that ran in a closed list, one per line, and "Not checked" as a
// link to the notes; the finding filters, the list's help and the key's lines about findings are
// hidden, and come back for a part with findings. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/clean.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { NO_PROBLEMS, checksLabel, cleanItem, showNotMeasured } from "./clean.js";
import { cardBody } from "./findings.js";
import { setWords } from "./i18n.js";

// A small stand-in for the DOM: elements with a tag, class, text, attributes and children.
class Node {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.className = "";
    this.children = [];
    this.text = "";
  }
  set textContent(t) {
    this.text = t;
  }
  get textContent() {
    return this.text + this.children.map((c) => (typeof c === "string" ? c : c.textContent)).join("");
  }
  append(...xs) {
    this.children.push(...xs);
  }
  replaceChildren(...xs) {
    this.text = "";
    this.children = xs;
  }
  addEventListener() {}
  setAttribute(name, value) {
    this[name] = value;
  }
  get childElementCount() {
    return this.children.filter((c) => typeof c !== "string").length;
  }
  // Every piece of text with the language that a screen reader speaks it in.
  spoken(lang = "own") {
    const here = this.lang || lang;
    const own = this.text ? [[here, this.text]] : [];
    return own.concat(...this.children.map((c) => (typeof c === "string" ? [[here, c]] : c.spoken(here))));
  }
  find(tag) {
    return this.all(tag)[0];
  }
  all(tag) {
    const out = [];
    for (const c of this.children) {
      if (typeof c === "string") continue;
      if (c.tagName === tag.toUpperCase()) out.push(c);
      out.push(...c.all(tag));
    }
    return out;
  }
}
const doc = { createElement: (tag) => new Node(tag) };

// The checks of the clean test part, as the analysis lists them (lower case, rule-id order).
const CHECKS = ["sharp inside corner", "deep hole", "face that the tool cannot reach"];

test("the headline is one line: No problems found.", () => {
  const li = cleanItem(doc, CHECKS);
  assert.equal(li.className, "none");
  const head = li.children[0];
  assert.equal(head.tagName, "P");
  assert.equal(head.textContent, NO_PROBLEMS);
  assert.equal(head.find("strong").textContent, "No problems found.");
  assert.doesNotMatch(li.textContent, /Checked: |all faces reachable/);
});

test("the checks are a closed list under the headline, one per line", () => {
  const li = cleanItem(doc, CHECKS);
  const box = li.children[1];
  assert.equal(box.tagName, "DETAILS");
  assert.equal(box.open, undefined, "closed");
  assert.equal(box.find("summary").textContent, "What was checked (3 checks)");
  assert.deepEqual(
    box.find("ul").all("li").map((x) => x.textContent),
    ["Sharp inside corner", "Deep hole", "Face that the tool cannot reach"],
  );
  assert.equal(checksLabel(17), "What was checked (17 checks)");
  assert.equal(checksLabel(1), "What was checked (1 check)");
  setWords("tr", {});
  const turkish = cleanItem(doc, ["iç köşe", "ısı"]).find("ul").all("li");
  setWords("en", {});
  assert.deepEqual(turkish.map((x) => x.textContent), ["İç köşe", "Isı"], "Turkish has two letters i");
});

// The page and the checker speak one language (CamCraftLabs#1676): the page's own words come from its
// catalog, the checker's are as given, and only the titles of the sources are marked as English.
test("a card in another language has the page's words from the catalog and the checker's as given", () => {
  const spoken = (li, lang) => li.spoken().filter(([l, t]) => l === lang && /\p{L}/u.test(t)).map(([, t]) => t.trim());
  setWords("de", {
    "No problems found.": "Keine Probleme gefunden.",
    "What was checked ({n} checks)": { one: "Was geprüft wurde ({n} Prüfung)", other: "Was geprüft wurde ({n} Prüfungen)" },
    "Not checked: see the <1>notes below</1>.": "Nicht geprüft: siehe die <1>Hinweise unten</1>.",
    Costly: "Teuer",
    "Measured:": "Gemessen:",
    "<1/>; limit <2/>": "<1/>; Grenze <2/>",
    "Trade-off: <1/>": "Nachteil: <1/>",
    "<1>Sources</1> ({n})": "<1>Quellen</1> ({n})",
    "{n} places": { one: "{n} Stelle", other: "{n} Stellen" },
  });
  globalThis.document = doc;
  try {
    const clean = cleanItem(doc, ["scharfe Innenecke"]);
    assert.equal(clean.textContent, "Keine Probleme gefunden.Was geprüft wurde (1 Prüfung)Scharfe InneneckeNicht geprüft: siehe die Hinweise unten.");
    const first = { rule_id: "MOLD-WALL", what: "WAS: dünn", why: { measured: "MASS", limit: "GRENZE", text: "GRUND" }, location: { detail: "ORT" }, suggestions: [{ fix: "ABHILFE", trade_off: "KOSTEN" }] };
    const look = { title: "TITEL", rest: "REST", sources: [{ before: "A Book, p. 1", after: "" }] };
    const body = (card) => {
      const li = doc.createElement("li");
      cardBody(li, { kind: "costly", first, ...card }, look, () => {});
      return li;
    };
    const one = body({ places: [{}], faces: [1] });
    assert.deepEqual(spoken(one, "en"), ["A Book, p. 1"], "a title of a source stays English");
    assert.match(one.textContent, /^TeuerMOLD-WALLTITEL: REST.*Gemessen: MASS; Grenze GRENZE.*ABHILFENachteil: KOSTENQuellen \(1\)/);
    const many = body({ first: { ...first, suggestions: [], no_safe_suggestion: "WARUM" }, places: [{}, {}], faces: [] });
    assert.match(many.textContent, /TITEL: 2 Stellen.*Fix: no safe fix: WARUM/, "a text that the catalog lacks is English");
  } finally {
    delete globalThis.document;
    setWords("en", {});
  }
});

test("Not checked links to the notes", () => {
  const not = cleanItem(doc, CHECKS).children[2];
  assert.equal(not.textContent, "Not checked: see the notes below.");
  assert.equal(not.find("a").href, "#notes");
});

// CamCraftLabs#1618: "No problems found." does not stand alone when a wall was not measured.
test("what was not measured stands above the list, and nothing when all was measured", () => {
  const list = new Node("ul");
  list.replaceChildren = (...xs) => {
    list.children = xs;
  };
  showNotMeasured(doc, list, ["Wall not measured: one.", "Wall not measured: two."]);
  assert.deepEqual(list.all("li").map((x) => x.textContent), ["Wall not measured: one.", "Wall not measured: two."]);
  assert.equal(list.hidden, false);
  showNotMeasured(doc, list, []);
  assert.equal(list.children.length, 0);
  assert.equal(list.hidden, true);
  const app = readFileSync(new URL("./app.js", import.meta.url), "utf8");
  assert.match(app, /showNotMeasured\(document, \$\("not-measured"\), a\.not_measured \?\? \[\]/);
  const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  assert.ok(html.indexOf('<ul id="not-measured"') < html.indexOf('<ol id="findings"'));
  assert.match(html, /<ul id="not-measured"[^>]* hidden>/);
});

// The static page takes its words from the English catalog (CamCraftLabs#711).
test("the live page uses the same words as the static page", () => {
  const catalog = readFileSync(new URL("../../machinability/src/text/en/s_to_z.rs", import.meta.url), "utf8");
  const has = (id, text) => assert.ok(catalog.includes(`("${id}", "${text}"),`), `${id}: ${text}`);
  has("summary.no_problems", NO_PROBLEMS);
  has("summary.checks.one", checksLabel(1).replace("1", "{n}"));
  has("summary.checks.other", checksLabel(17).replace("17", "{n}"));
  has("summary.not_checked", cleanItem(doc, CHECKS).children[2].textContent);
});

test("app.js shows the clean list and hides the finding filters, help and key lines only then", () => {
  const app = readFileSync(new URL("./app.js", import.meta.url), "utf8");
  assert.match(app, /list\.show\(a\.report\.findings, a\.marks, r\.cards \?\? \[\], cleanItem\(document, a\.checks \?\? \[\]\), gone, same\), \(part\) => showScore\(\$, part\)\);\n\s*showClean\(a\.report\.findings\.length === 0\);/);
  const body = app.slice(app.indexOf("function showClean(clean)"), app.indexOf("\n}\n", app.indexOf("function showClean(clean)")));
  for (const what of ['$("legend").hidden = clean', '$("list-hint").hidden = clean', '#view-key li[data-findings]']) {
    assert.ok(body.includes(what), what);
  }
  const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  assert.match(html, /<p id="list-hint" class="hint">Choose a finding/);
  assert.equal([...html.matchAll(/<li data-findings>/g)].length, 2, "the key's two lines about findings");
  assert.doesNotMatch(html, /<li data-findings>[^<]*Envelope/, "the box lines stay");
  const css = readFileSync(new URL("./style.css", import.meta.url), "utf8");
  assert.match(css, /\.legend\[hidden\]/, "the legend's display:flex does not beat hidden");
});
