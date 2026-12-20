// Tests of clean.js and its use in app.js (CamCraftLabs#337): a part with no findings shows just
// "No problems found.", the checks that ran in a closed list, one per line, and "Not checked" as a
// link to the notes; the finding filters, the list's help and the key's lines about findings are
// hidden, and come back for a part with findings. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/clean.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { NO_PROBLEMS, checksLabel, cleanItem } from "./clean.js";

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
});

test("Not checked links to the notes", () => {
  const not = cleanItem(doc, CHECKS).children[2];
  assert.equal(not.textContent, "Not checked: see the notes below.");
  assert.equal(not.find("a").href, "#notes");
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
  assert.match(app, /list\.show\(a\.report\.findings, a\.marks, r\.cards \?\? \[\], cleanItem\(document, a\.checks \?\? \[\]\)\);\n\s*showClean\(a\.report\.findings\.length === 0\);/);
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
