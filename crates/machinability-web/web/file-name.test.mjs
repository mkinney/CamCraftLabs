// Tests of file-name.js (CamCraftLabs#333): the line under the file chooser names the file being
// checked, and is hidden when there is none. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/file-name.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { checkingText, showFileName } from "./file-name.js";

test("the line reads Checking: and the name", () => {
  assert.equal(checkingText("part.step"), "Checking: part.step");
  assert.equal(checkingText("part-fixed.step"), "Checking: part-fixed.step");
});

test("a name shows the line; no file hides and empties it", () => {
  const line = { textContent: "", hidden: true };
  showFileName(line, "bracket.sc");
  assert.deepEqual(line, { textContent: "Checking: bracket.sc", hidden: false });
  showFileName(line, null);
  assert.deepEqual(line, { textContent: "", hidden: true });
  showFileName(line, "a.step");
  showFileName(line, undefined);
  assert.deepEqual(line, { textContent: "", hidden: true });
});

// app.js sets the name at each way a file comes in: a drop or a choice (useFile), the example part
// and a fixed part (setFile), and clears it when a file cannot be checked (drop).
test("app.js names the file for a drop, a choice, the example and a fixed part", () => {
  const app = readFileSync(new URL("./app.js", import.meta.url), "utf8");
  const calls = [...app.matchAll(/^\s*setFile\((.*)\);$/gm)].map((m) => m[1].trim());
  assert.ok(calls.includes("{ name: file.name, bytes }"), `a drop or choice: ${calls}`);
  // The two example buttons share loadExample(name, response) (CamCraftLabs#267).
  assert.ok(calls.includes("{ name, bytes }"), `the example parts: ${calls}`);
  assert.match(app, /loadExample\("example\.step", fetch\("example\.step"/, "the T-slot example");
  assert.match(app, /loadExample\("machinability_demo\.step", fetch\("machinability_demo\.step"/, "the demo part");
  assert.ok(calls.includes("{ name, bytes: new TextEncoder().encode(r.step) }"), `a fixed part: ${calls}`);
  assert.ok(calls.includes("null"), `cleared when a file cannot be checked: ${calls}`);
  assert.doesNotMatch(app, /^\s*current = /m, "current is set only through setFile");
});

test("the page has the line under the chooser, inside the drop box, read out when it changes", () => {
  const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
  assert.match(html, /<input id="file" [^>]*>\n<p id="file-name" class="file-name" aria-live="polite" hidden><\/p>/);
  const drop = html.slice(html.indexOf('<div id="drop"'), html.indexOf('<div class="settings">'));
  assert.ok(drop.includes('id="file-name"'), "inside the drop box");
});
