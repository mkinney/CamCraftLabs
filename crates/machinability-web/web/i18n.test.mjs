// Tests of the page's words (CamCraftLabs#1676): i18n.js, page-text.js and sketch-text.js, with a stand-in
// for the DOM. Original code; Node 20 or later. Usage: node --test crates/machinability-web/web/i18n.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { Told, capital, live, rewrite, rich, say, sentences, setWords, t, tn, told } from "./i18n.js";
import { readPage } from "./page-text.js";
import { labels } from "./sketch-text.js";

class Text {
  nodeType = 3;
  constructor(data) {
    this.data = data;
  }
  get textContent() {
    return this.data;
  }
}
class Element {
  nodeType = 1;
  constructor(localName, attributes = {}, ...inside) {
    this.localName = localName;
    this.attributes = { ...attributes };
    this.replaceChildren(...inside);
  }
  get dataset() {
    return { code: this.attributes["data-code"] };
  }
  get children() {
    return this.childNodes.filter((n) => n.nodeType === 1);
  }
  get textContent() {
    return this.childNodes.map((n) => n.textContent).join("");
  }
  set textContent(text) {
    this.replaceChildren(text);
  }
  replaceChildren(...nodes) {
    this.childNodes = nodes.map((n) => (typeof n === "string" ? new Text(n) : n));
  }
  getAttribute(name) {
    return this.attributes[name] ?? null;
  }
  hasAttribute(name) {
    return name in this.attributes;
  }
  setAttribute(name, value) {
    this.attributes[name] = value;
  }
  removeAttribute(name) {
    delete this.attributes[name];
    delete this[name];
  }
  querySelector(what) {
    const name = what.slice(1, -1);
    return this.children.find((c) => c.hasAttribute(name) || c.querySelector(what)) ?? null;
  }
}
const h = (name, attributes, ...inside) => new Element(name, attributes, ...inside);

test.afterEach(() => setWords("en", {}));

test("a text is the translation of exactly the English text, and English when there is none", () => {
  assert.equal(t("Read {name}", { name: "a.step" }), "Read a.step");
  setWords("de", { "Read {name}": "{name} gelesen" });
  assert.equal(t("Read {name}", { name: "{x}.step" }), "{x}.step gelesen", "a value is no place for another value");
  assert.equal(t("Read {names}", { name: "a.step" }), "Read {names}");
});

test("the missing texts stand on <html>, for the browser tests", () => {
  globalThis.document = { documentElement: { dataset: {} } };
  try {
    setWords("de", { Fix: "Abhilfe" });
    t("Fix");
    assert.equal(document.documentElement.dataset.untranslated, "");
    t("New words");
    assert.equal(document.documentElement.dataset.untranslated, "New words");
  } finally {
    delete globalThis.document;
  }
});

test("a count takes the form that the language has for it", () => {
  const places = (n) => tn(n, "{n} place", "{n} places");
  assert.deepEqual([places(1), places(2)], ["1 place", "2 places"]);
  setWords("ru", { "{n} places": { one: "{n} место", few: "{n} места", many: "{n} мест", other: "{n} места" } });
  assert.deepEqual([1, 3, 5, 21].map(places), ["1 место", "3 места", "5 мест", "21 место"]);
  setWords("ja", { "{n} places": { other: "{n} か所" } });
  assert.deepEqual([1, 2].map(places), ["1 か所", "2 か所"]);
});

test("in a language from right to left each value is set apart", () => {
  setWords("ar", { "limit {x}": "الحد {x}" });
  assert.equal(t("limit {x}", { x: "-3 mm" }), "الحد \u2068-3 mm\u2069");
});

test("sentences have no space between them in Chinese and Japanese, and a capital is the language's", () => {
  assert.equal(sentences("A.", "", null, "B."), "A. B.");
  setWords("zh-CN", {});
  assert.equal(sentences("甲。", "乙。"), "甲。乙。");
  setWords("tr", {});
  assert.equal(capital("iki"), "İki");
});

test("a link in a sentence is the page's element, and HTML in a catalog is only text", () => {
  setWords("de", { "See the <1>notes</1> of <2/>.": "Von <2/>: <1>Hinweise <b>hier</b></1>." });
  const a = h("a", { href: "#notes" });
  const name = h("bdi", {}, "a.step");
  const got = rich("See the <1>notes</1> of <2/>.", [a, name]);
  assert.deepEqual(got, ["Von ", name, ": ", a, "."]);
  assert.equal(a.textContent, "Hinweise <b>hier</b>");
  assert.deepEqual([a.children.length, a.getAttribute("href")], [0, "#notes"]);
});

test("what a script wrote is written again in the new language, and what left the page is not", () => {
  const status = h("p");
  const gone = h("p");
  const plain = h("p");
  say(status, () => t("Ready."));
  say(plain, "a.step");
  live(gone, (e) => (e.textContent = t("Ready.")));
  gone.isConnected = false;
  const error = new Told("No {x}", { x: 1 });
  setWords("de", { "Ready.": "Bereit.", "No {x}": "Kein {x}" });
  rewrite();
  assert.deepEqual([status, plain, gone].map((e) => e.textContent), ["Bereit.", "a.step", "Ready."]);
  assert.deepEqual([error.message, told(error)(), String(error)], ["No 1", "Kein 1", "Kein 1"]);
});

test("the texts of a page: sentences with their links, attributes, and the marks that keep a text", () => {
  const link = h("a", { href: "#x" }, "the plugin");
  const box = h("input", {});
  const body = h("body", { "data-drop": "Drop it" },
    h("p", {}, "Get\n  ", link, " with ", h("code", {}, "npm"), "."),
    h("label", {}, box, " Rotary axis"),
    h("h1", { translate: "no" }, "machinability"),
    h("select", { "data-code": "", "aria-label": "Press" }, h("option", {}, "None")),
    h("a", { "data-code": "all", "aria-label": "Use this press" }, "Use"),
    h("td", {}, h("span", { "data-t": "" }, "Shot 1,5 to 30 g")),
    h("p", {}, "New words"),
    h("img", { alt: "A plate" }),
    h("b", {}, "1"),
  );
  const show = readPage(body);
  const [p, label, h1, select, use, td, fresh, img, number] = body.children;
  setWords("de", {
    "Drop it": "Ablegen", "Get <1>the plugin</1> with <2/>.": "Mit <2/>: <1>das Plugin</1>.", "Rotary axis": "Drehachse",
    Press: "Presse", None: "FALSCH", "Use this press": "FALSCH", "Shot {1} to {2} g": "Schuss {1} bis {2} g", "A plate": "Eine Platte",
  });
  show();
  assert.equal(body.getAttribute("data-drop"), "Ablegen");
  assert.equal(p.textContent, "Mit npm: das Plugin.");
  assert.equal(p.children[1], link, "the link is the same element");
  assert.deepEqual([label.children[0], label.textContent], [box, " Drehachse"]);
  assert.equal(h1.textContent, "machinability");
  assert.deepEqual([select.getAttribute("aria-label"), select.textContent], ["Presse", "None"]);
  assert.deepEqual([use.getAttribute("aria-label"), use.textContent], ["Use this press", "Use"]);
  assert.equal(td.textContent, "Schuss 1,5 bis 30 g");
  assert.deepEqual([img.getAttribute("alt"), number.textContent, number.lang], ["Eine Platte", "1", undefined], "a number alone is no text");
  assert.deepEqual([fresh.textContent, fresh.lang, p.lang], ["New words", "en", undefined], "a text without a translation is marked as English");
  setWords("en", {});
  show();
  assert.equal(p.textContent, "Get the plugin with npm.");
  assert.equal(td.textContent, "Shot 1,5 to 30 g");
});

test("the lines of a sketch at one place are one label, and a number is none", () => {
  const at = (x, y, text) => h("text", { x, y }, text);
  const got = labels([at(10, 20, "draft"), at(10, 34, "angle"), at(10, 90, "wall"), at(80, 95, "1.5"), at(80, 109, "mm thick")]);
  assert.deepEqual(got.map((g) => g.text), ["draft angle", "wall", "1.5 mm thick"]);
  assert.deepEqual(got.map((g) => g.lines.length), [2, 1, 2]);
});
