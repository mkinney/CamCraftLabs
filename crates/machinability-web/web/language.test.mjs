// Tests of the language of the page (CamCraftLabs#1106, CamCraftLabs#1676, language.js), without a browser.
// Original code; Node 20 or later. Usage: node --test crates/machinability-web/web/language.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { live, setWords, t } from "./i18n.js";
import { KEY, createLanguage, pick, sharedLanguage, withLanguage } from "./language.js";

const TAGS = ["en", "ar", "de", "no", "pt", "zh-CN"];
const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

// A page with the list, the line on the translation and <html>; `words`: tag -> its catalog or a failure.
function page({ kept = null, search = "", languages = [], words = {}, storage = null } = {}) {
  const store = new Map(kept ? [[KEY, kept]] : []);
  let onChange;
  const select = { options: TAGS.map((value) => ({ value, lang: { no: "nb", pt: "pt-BR" }[value] ?? value })), value: "en", addEventListener: (_, f) => (onChange = f) };
  const note = { hidden: true };
  const root = {};
  const asked = [];
  const kept_ = [];
  const calls = { show: 0, changed: 0 };
  const catalogs = Object.fromEntries(TAGS.slice(1).map((tag) => [tag, async () => {
    asked.push(tag);
    const answer = await (words[tag] ?? {});
    if (answer instanceof Error) throw answer;
    return { ok: !answer.status, status: answer.status ?? 200, json: async () => answer };
  }]));
  const language = createLanguage(
    { select, note, root }, catalogs,
    { search: () => search, languages, storage: storage ?? (() => ({ getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) })), keep: (tag) => kept_.push(tag) },
    () => (calls.show += 1), () => (calls.changed += 1),
  );
  const choose = (value) => {
    select.value = value;
    return onChange();
  };
  return { language, select, note, root, store, asked, kept: kept_, calls, choose };
}

test.afterEach(() => setWords("en", {}));

test("English loads no catalog and changes nothing", async () => {
  const p = page({ languages: ["en-GB", "de"] });
  await p.language.ready;
  assert.deepEqual([p.language.tag(), p.asked, p.calls, p.note.hidden], ["en", [], { show: 0, changed: 0 }, true]);
});

test("the first visit: the address, then the kept choice, then the browser's language, then English", async () => {
  for (const [given, want] of [
    [{ search: "?lang=ar", kept: "de", languages: ["no"] }, "ar"],
    [{ search: "?lang=xx", kept: "de", languages: ["no"] }, "de"],
    [{ languages: ["fr", "nb-NO", "de"] }, "no"],
    [{ languages: ["pt-PT"] }, "pt"],
    [{ languages: ["fr"] }, "en"],
  ]) {
    const p = page(given);
    await p.language.ready;
    assert.equal(p.language.tag(), want, JSON.stringify(given));
    assert.deepEqual(p.asked, want === "en" ? [] : [want], "only the chosen language is loaded");
    assert.equal(p.select.value, want);
  }
});

test("a traditional Chinese browser gets its next language, a simplified one Chinese", () => {
  assert.equal(pick(["zh-TW", "de"], TAGS), "de");
  assert.equal(pick(["zh-Hant-HK"], TAGS), "en");
  for (const tag of ["zh", "zh-CN", "zh-Hans", "zh-Hans-CN", "zh-SG"]) assert.equal(pick([tag], TAGS), "zh-CN", tag);
});

test("a choice writes the page again, is kept and put in the address, and the part is checked again", async () => {
  const p = page({ words: { ar: { Material: "المادة" } } });
  await p.language.ready;
  const line = {};
  live(line, (e) => (e.textContent = t("Material")));
  await p.choose("ar");
  assert.equal(line.textContent, "المادة");
  assert.deepEqual([p.root.lang, p.root.dir, p.note.hidden], ["ar", "rtl", false]);
  assert.deepEqual([p.store.get(KEY), p.kept, p.calls], ["ar", ["ar"], { show: 1, changed: 1 }]);
  await p.choose("no");
  assert.deepEqual([p.root.lang, p.root.dir], ["nb", "ltr"]);
  await p.choose("en");
  assert.equal(line.textContent, "Material");
  assert.deepEqual([p.root.lang, p.root.dir, p.note.hidden, p.calls.changed], ["en", "ltr", true, 3]);
});

test("a catalog that does not load leaves the page as it is and says so", async () => {
  for (const [fault, why] of [[{ status: 404 }, "HTTP 404"], [new TypeError("no answer"), "no answer"]]) {
    const p = page({ words: { de: fault } });
    await p.language.ready;
    await p.choose("de");
    assert.deepEqual([p.language.tag(), p.select.value, p.note.hidden, p.calls.show], ["en", "en", false, 0]);
    assert.match(p.note.textContent, new RegExp(`did not load \\(${why}\\)`));
  }
});

test("the newest choice wins over one that is still loading", async () => {
  let late;
  const p = page({ words: { de: new Promise((resolve) => (late = resolve)) } });
  await p.language.ready;
  const first = p.choose("de");
  await p.choose("no");
  late({});
  await first;
  assert.deepEqual([p.language.tag(), p.root.lang, p.calls.changed], ["no", "nb", 1]);
});

test("no storage: a choice still holds", async () => {
  const p = page({ storage: () => { throw new Error("storage is off"); } });
  await p.language.ready;
  await p.choose("de");
  assert.equal(p.language.tag(), "de");
});

test("the language in the address keeps the other values of the address", () => {
  const link = "url=https%3A%2F%2Ffiles.example%2Fmy%20part.step";
  assert.equal(withLanguage(`/m/?${link}&press=tormach`, "de"), `/m/?${link}&press=tormach&lang=de`);
  assert.equal(withLanguage(`/m/?lang=de&${link}`, "zh-CN"), `/m/?${link}&lang=zh-CN`);
  assert.equal(withLanguage("/m/?lang=de", null), "/m/");
  assert.equal(withLanguage("/m/", "en"), "/m/?lang=en");
  assert.equal(sharedLanguage("?press=x&lang=de"), "de");
  assert.equal(sharedLanguage("?language=de"), null);
});

test("both pages have one list beside the theme buttons, each language under its own name, and a catalog for each", async () => {
  for (const web of ["./", "../../moldability-web/web/"]) {
    const html = read(`${web}index.html`).replace(/<!--[\s\S]*?-->/g, "");
    const header = html.match(/<header class="top">([\s\S]*?)<\/header>/)[1];
    assert.ok(header.indexOf('id="theme"') < header.indexOf('<select id="language"'), web);
    assert.equal([...html.matchAll(/<option value="de"/g)].length, 1, "no second list of languages");
    const options = [...header.matchAll(/<option value="([^"]+)" lang="([^"]+)"[^>]*>([^<]+)</g)];
    const { CATALOGS } = await import(new URL(`${web}catalogs.js`, import.meta.url));
    assert.deepEqual(options.map((m) => m[1]).sort(), ["en", ...Object.keys(CATALOGS)].sort(), web);
    assert.ok(options.length >= 23, `${web}: ${options.length}`);
    for (const [, tag, lang, name] of options) assert.equal(name.toLowerCase(), new Intl.DisplayNames([lang], { type: "language" }).of(lang === "zh-CN" ? "zh-Hans" : lang).toLowerCase(), tag);
    assert.match(html, /<p id="language-note"[^>]* hidden>Machine translated, not reviewed by a native speaker\. <a href="[^"]*\/issues\/new"/);
  }
});
