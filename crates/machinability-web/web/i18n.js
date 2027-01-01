// The page's words in the chosen language (CamCraftLabs#1676). Original code. The English text is the
// source and the key: t("All limits") gives the translation of exactly this text, or the English text when
// the catalog has none. scripts/page-text/find_texts.py finds each text by its call, so a call has the text
// itself in straight quotes, or `mark("...")` has it where a table holds it. The catalog of the chosen
// language is the only one that is loaded (language.js). A text of a catalog goes in as text, never as HTML:
// a link inside a sentence is <1>...</1> in the text, and rich() puts the page's own element there.

import { apart, dirOf, runsApart } from "./bidi.js";

let words = {}; // the English text -> its translation; for a count -> {one, few, ..., other}
let language = "en";
const shown = new Map(); // element -> what writes its text, for the texts that a script puts on the page
const missing = new Set();

// A text that a table holds and t() gets later.
export const mark = (english) => english;

const ordered = (entry) =>
  typeof entry === "string" ? runsApart(entry) : Object.fromEntries(Object.entries(entry).map(([k, v]) => [k, ordered(v)]));

export function setWords(tag, catalog) {
  language = tag;
  words = dirOf(tag) === "rtl" ? ordered(catalog) : catalog;
  missing.clear();
  note();
}

// The texts that the chosen language lacks stand on <html>, where the browser tests read them.
function note() {
  if (globalThis.document?.documentElement) document.documentElement.dataset.untranslated = [...missing].join("\n");
}

// The chosen language, for what it decides: Turkish writes the capital of "i" with its dot.
export const capital = (text) => text.charAt(0).toLocaleUpperCase(language) + text.slice(1);

export const isEnglish = () => language === "en";

// Whether the page shows `english` in the chosen language.
export const has = (english) => language === "en" || words[english] !== undefined;

function find(english) {
  if (has(english)) return words[english] ?? english;
  missing.add(english);
  note();
  return english;
}

// A value in a sentence that goes from right to left is set apart, so that "-3 mm" or a file name keeps its order.
const value = (v) => (dirOf(language) === "rtl" ? `\u2068${v}\u2069` : apart(String(v)));
const fill = (text, values) => text.replace(/\{(\w+)\}/g, (all, k) => (k in values ? value(values[k]) : all));

// `english` in the chosen language, with `values` for its {names}.
export const t = (english, values = {}) => fill(find(english), values);

// A text with a count: `{n}` is `n`. The entry of the catalog has a form for each kind of count that the
// language has (Intl.PluralRules), under the English text for many.
export function tn(n, one, other, values = {}) {
  const all = { n, ...values };
  if (!has(other) || language === "en") return fill(n === 1 ? one : find(other), all);
  const forms = words[other];
  return fill(forms[new Intl.PluralRules(language).select(n)] ?? forms.other, all);
}

// Sentences in a row: Chinese and Japanese write no space between them.
export const sentences = (...list) => list.filter(Boolean).join(/^(zh|ja)/.test(language) ? "" : " ");

// What `english` is with the page's own elements in it, as nodes and texts for replaceChildren(): <1>words</1>
// is parts[0] with these words, <2/> is parts[1] as it is.
export function rich(english, parts, values = {}) {
  const open = [[]];
  for (const piece of t(english, values).split(/(<\/?\d+\/?>)/)) {
    const [, close, n, whole] = /^<(\/?)(\d+)(\/?)>$/.exec(piece) ?? [];
    if (!n) {
      if (piece) open.at(-1).push(piece);
    } else if (whole) open.at(-1).push(parts[n - 1]);
    else if (!close) open.push([]);
    else {
      const inner = open.pop();
      parts[n - 1].replaceChildren(...inner);
      open.at(-1).push(parts[n - 1]);
    }
  }
  return open[0];
}

// Writes `element` with `write(element)`, now and after each change of the language.
export function live(element, write) {
  shown.set(element, write);
  write(element);
}

export function rewrite() {
  for (const [element, write] of [...shown]) {
    if (element.isConnected === false) shown.delete(element); // a newer element took its place
    else write(element);
  }
}

// Puts a message in `element`: a text, or a function that gives it, which a change of the language calls again.
export const say = (element, message) =>
  live(element, () => {
    element.textContent = typeof message === "function" ? message() : message;
  });

// A problem with a plain message for the person, as opposed to a fault in the code: new Told("...", {name}).
export class Told extends Error {
  constructor(english, values = {}) {
    super(t(english, values));
    this.again = () => t(english, values);
  }
  // As a value of another text: in the language of that moment.
  toString() {
    return this.again();
  }
}

// The message of a caught error, for say().
export const told = (e) => e.again ?? (() => e.message);
