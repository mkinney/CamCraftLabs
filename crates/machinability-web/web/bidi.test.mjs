// Tests of the direction of the checker's words (CamCraftLabs#1106, bidi.js) and of its use on both
// pages. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/bidi.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { apart, dirOf, runsApart, textDir } from "./bidi.js";
import { wayText } from "./holdways.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

test("Arabic and Hebrew go from right to left, the other languages do not", () => {
  for (const tag of ["ar", "he", "fa", "ar-EG"]) assert.equal(dirOf(tag), "rtl", tag);
  for (const tag of ["en", "de", "zh-CN", "hi", "", undefined]) assert.equal(dirOf(tag), "ltr", String(tag));
});

test("a right-to-left piece of an English line is set apart, and no other piece changes", () => {
  assert.equal(apart("ملزمة"), "\u2068ملزمة\u2069");
  assert.equal(apart("a vise, 3 mm"), "a vise, 3 mm");
  assert.equal(wayText({ name: "ملزمة", reason: "وجهان", watch: "الرفع" }), "\u2068ملزمة\u2069 (\u2068وجهان\u2069; watch: \u2068الرفع\u2069)");
});

test("a text that starts with a value still goes from right to left", () => {
  assert.equal(textDir("\u20663 mm\u2069 أو أكثر"), "rtl");
  assert.equal(textDir("EDM أو التخليق"), "rtl");
  for (const text of ["3 mm", "3 mm or more", "-3", ""]) assert.equal(textDir(text), "auto", text);
});

test("numbers, units and Latin names in an Arabic text of the page keep their order", () => {
  const shown = (text) => runsApart(text).replaceAll("\u2066", "[").replaceAll("\u2069", "]");
  assert.equal(shown("ألومنيوم 6061-T6 (الافتراضي)"), "ألومنيوم [6061-T6] (الافتراضي)");
  assert.equal(shown("(تم الفحص في {seconds} s)."), "(تم الفحص في [{seconds} s]).");
  assert.equal(shown("أكثر من 70 % (MACH-NEAR-TRAVEL): لون"), "أكثر من [70 % (MACH-NEAR-TRAVEL)]: لون");
  assert.equal(shown("3 mm = R1.5، 1/8 بوصة"), "[3 mm = R1.5]، [1/8] بوصة");
  assert.equal(shown("الحد +Z أو -3 mm"), "الحد [+Z] أو [-3 mm]");
  assert.equal(shown("انظر <1>الملاحظات</1> في <2/>، {name}"), "انظر <1>الملاحظات</1> في <2/>، {name}");
});

// The same languages as the reports (crates/findings/src/bidi.rs).
test("the page and the reports have the same right-to-left languages", () => {
  const rust = read("../../findings/src/bidi.rs").match(/Some\(((?:"\w+"(?: \| )?)+)\)/)[1];
  const tags = [...rust.matchAll(/"(\w+)"/g)].map((m) => m[1]);
  assert.equal(tags.length, 4);
  for (const tag of tags) assert.equal(dirOf(tag), "rtl", tag);
});

test("the parts that show the checker's words turn with their language", () => {
  const css = read("./style.css");
  // The view, its buttons and the theme buttons are the page's own and stay as they are.
  const results = css.split("\n").filter((line) => /^\s*(#findings|\.finding|\.fix-outcome|\.other-ways|\.places|\.place|\.dot|\.head|th, td)\b/.test(line));
  assert.ok(results.length > 20, `${results.length} rules`);
  for (const line of results) assert.doesNotMatch(line, /-(left|right)\b|: (left|right)\b/, line);
  assert.doesNotMatch(read("../../moldability-web/web/mold.css"), /-(left|right)\b/);
  assert.match(css, /^svg \{ direction: ltr; \}$/m, "a drawing keeps its places");
  assert.match(css, /#deductions \.num \{ direction: ltr;/, "a minus stays before its number");
});

test("both pages ship the module", () => {
  assert.match(read("../build.sh"), /"\$here"\/web\/bidi\.js/);
  assert.match(read("../../moldability-web/build.sh"), /for f in bidi boxes /);
});
