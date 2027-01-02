// The texts that index.html holds, in the chosen language (CamCraftLabs#1676). Original code. The page is
// written in English, and this finds its texts, so a new paragraph needs nothing but its words.
// scripts/page-text/find_texts.py reads index.html by the same rules:
// - An element with words of its own is one text. Its elements are <1>...</1> in it, counted from 1; <code>
//   and translate="no" are <1/> and stay as they are. An element without words at either end of the text (a
//   check box, a swatch) is no part of it.
// - translate="no": stays English (a name, a source). data-code: a script writes it (i18n.js live);
//   data-code="all": its attributes too.
// - data-t: a text with data in it: each number of it is {1}, {2} ... (the table of the presses).
// - The attributes of ATTRIBUTES are texts too. A number alone is no text.
// The site build adds its bar, its line, its picture and its build commit to the page: these are read too.

import { has, rich, t } from "./i18n.js";

const ATTRIBUTES = ["title", "aria-label", "alt", "placeholder", "label", "data-label", "data-drop", "data-to-dark", "data-to-light"];
const LETTERS = /[a-z]{2}/i;
const NUMBER = /\d(?:[\d.,/-]*\d)?/g;

const wordsIn = (e) => e.textContent.trim() !== "";
const fixed = (e) => e.localName === "code" || e.getAttribute("translate") === "no" || !wordsIn(e);

// {text, parts, before, after} of an element with words of its own.
function sentence(element) {
  const nodes = [...element.childNodes].filter((n) => n.nodeType === 3 || n.nodeType === 1);
  const bare = (n) => n && (n.nodeType === 3 ? !n.data.trim() : !wordsIn(n));
  const before = [];
  const after = [];
  while (bare(nodes[0])) before.push(nodes.shift());
  if (before.length && /^\s/.test(nodes[0].data ?? "")) before.push(" ");
  while (bare(nodes.at(-1))) after.unshift(nodes.pop());
  const parts = [];
  const write = (list) =>
    list
      .map((n) => {
        if (n.nodeType === 3) return n.data;
        const k = parts.push(n);
        return fixed(n) ? `<${k}/>` : `<${k}>${write([...n.childNodes].filter((c) => c.nodeType === 3 || c.nodeType === 1))}</${k}>`;
      })
      .join("");
  return { text: write(nodes).replace(/\s+/g, " ").trim(), parts, before, after };
}

// Finds the texts under `root` and gives show(), which writes them in the chosen language.
export function readPage(root, title = null) {
  const writers = [];
  // A text that the catalog lacks is English, and is marked so for a screen reader.
  const marked = (e, english) => {
    if (has(english)) {
      e.removeAttribute("lang");
      e.removeAttribute("dir");
    } else {
      e.lang = "en";
      e.dir = "ltr";
    }
  };
  function walk(e) {
    if (e.getAttribute("translate") === "no" || e.dataset.code === "all" || e.localName === "script") return;
    for (const name of ATTRIBUTES) {
      const english = e.getAttribute(name);
      if (english && LETTERS.test(english)) writers.push(() => e.setAttribute(name, t(english)));
    }
    if (e.hasAttribute("data-code")) return;
    if (e.hasAttribute("data-t")) {
      const numbers = {};
      let n = 0;
      const english = e.textContent.replace(NUMBER, (x) => {
        numbers[(n += 1)] = x;
        return `{${n}}`;
      });
      writers.push(() => {
        e.textContent = t(english, numbers);
        marked(e, english);
      });
      return;
    }
    const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
    if (!own || e.querySelector("[data-t]")) {
      for (const child of e.children) walk(child);
      return;
    }
    const { text, parts, before, after } = sentence(e);
    if (!LETTERS.test(text)) return;
    writers.push(() => {
      e.replaceChildren(...before, ...rich(text, parts), ...after);
      marked(e, text);
    });
  }
  walk(root);
  if (title) {
    const english = title.textContent;
    writers.push(() => {
      title.textContent = t(english);
    });
  }
  return () => writers.forEach((write) => write());
}
