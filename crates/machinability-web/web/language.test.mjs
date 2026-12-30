// Tests of the language list of the page (CamCraftLabs#1106, language.js), without a browser.
// Original code; Node 20 or later. Usage: node --test crates/machinability-web/web/language.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { RESULT_IDS, createLanguage } from "./language.js";

const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");

function page(kept) {
  const store = new Map(kept ? [["machinability-language", kept]] : []);
  let onChange;
  const select = { options: ["en", "de", "nl"].map((value) => ({ value })), value: "en", ownerDocument: { createElement: (tag) => ({ tag }) }, addEventListener: (_, f) => (onChange = f) };
  const note = {};
  const results = [{}, {}];
  let runs = 0;
  const storage = () => ({ getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) });
  const language = createLanguage({ select, note, results }, storage, () => (runs += 1));
  const choose = (value) => {
    select.value = value;
    onChange();
  };
  return { language, select, note, results, store, choose, runs: () => runs };
}

test("English is the start, and its runs send no language", () => {
  const p = page();
  assert.deepEqual(p.language.add({ radius: 3 }), { radius: 3 });
  assert.equal(p.note.hidden, true);
  assert.equal(p.runs(), 0);
});

test("a choice is sent, kept, marked on the result and checked again", () => {
  const p = page();
  p.choose("nl");
  assert.deepEqual(p.language.add({ radius: 3 }), { radius: 3, language: "nl" });
  assert.equal(p.store.get("machinability-language"), "nl");
  assert.deepEqual(p.results.map((r) => r.lang), ["nl", "nl"]);
  assert.equal(p.note.hidden, false);
  assert.match(p.note.textContent, /no native speaker has checked/);
  assert.equal(p.runs(), 1);
  p.choose("en");
  assert.equal(p.note.hidden, true);
  assert.deepEqual(p.language.add({}), {});
});

test("the checker's words in the status line have their language", () => {
  const p = page("nl");
  assert.deepEqual(p.language.words("2 problemen"), { tag: "span", lang: "nl", dir: "ltr", textContent: "2 problemen" });
});

test("a right-to-left language turns the result, and English turns it back", () => {
  const p = page();
  p.choose("ar");
  assert.deepEqual(p.results.map((r) => r.dir), ["rtl", "rtl"]);
  assert.equal(p.language.words("مشكلتان").dir, "rtl");
  p.choose("en");
  assert.deepEqual(p.results.map((r) => r.dir), ["ltr", "ltr"]);
});

test("a kept language comes back, and one that the page does not have is English", () => {
  assert.equal(page("de").select.value, "de");
  assert.equal(page("xx").select.value, "en");
});

test("no storage gives English and a choice still works", () => {
  const select = { options: [{ value: "en" }, { value: "de" }], value: "en", addEventListener: (_, f) => (select.change = f) };
  const none = () => {
    throw new Error("storage is off");
  };
  const language = createLanguage({ select, note: {}, results: [] }, none, () => {});
  select.value = "de";
  select.change();
  assert.deepEqual(language.add({}), { language: "de" });
});

test("the page has the list, its note and the parts that show the checker's words", () => {
  for (const id of ["language", "language-note", ...RESULT_IDS]) assert.ok(html.includes(` id="${id}"`), id);
});
