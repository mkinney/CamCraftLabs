// Tests of index.html: each element id is used once. Two merges of the same change once left the
// Required finish select on the page twice (CamCraftLabs#349), so `$("finish")` and its label
// found only the first one. Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/page-ids.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const html = readFileSync(new URL("./index.html", import.meta.url), "utf8").replace(/<!--[\s\S]*?-->/g, "");

test("every id on the page is used once", () => {
  const ids = [...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(ids.includes("finish"), "the page has the Required finish select");
  const twice = [...new Set(ids.filter((id, i) => ids.indexOf(id) !== i))];
  assert.deepEqual(twice, [], "ids used more than once");
});

test("every label points at one control", () => {
  const fors = [...html.matchAll(/<label for="([^"]+)"/g)].map((m) => m[1]);
  const twice = [...new Set(fors.filter((f, i) => fors.indexOf(f) !== i))];
  assert.deepEqual(twice, [], "labels used more than once");
});
