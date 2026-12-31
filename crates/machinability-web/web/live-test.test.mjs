// Tests of the verdict of live-test.mjs (CamCraftLabs#329): when the live page after a deploy counts
// as the new build. No browser and no network. Run: node --test crates/machinability-web/web/live-test.test.mjs

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { cacheNote, problems, VERSIONED } from "./live-test.mjs";
import { PART, READY, useProblems } from "./live-use.mjs";

const SHA = "bc3a6e4f66738bc2a3ae8e10ad9f31da09a1f8e8";
const good = { commit: SHA, links: ["style.css?v=0123456789ab", "theme.js?v=abcdef012345", "app.js?v=00ff00ff00ff"] };

test("the new build with versioned links passes", () => {
  assert.deepEqual(problems(good, SHA), []);
});

test("an older page (the cached build of before the deploy) fails", () => {
  const bad = problems({ ...good, commit: "2ae69cb2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" }, SHA);
  assert.equal(bad.length, 1);
  assert.match(bad[0], /an older page was shown/);
  assert.match(problems({ ...good, commit: null }, SHA)[0], /no build commit/);
});

test("a link without its content version fails, and so does a page with no link", () => {
  const bad = problems({ ...good, links: ["style.css", "app.js?v=00ff00ff00ff", "theme.js?v=123"] }, SHA);
  assert.deepEqual(bad, ["link without a content version: style.css", "link without a content version: theme.js?v=123"]);
  assert.deepEqual(problems({ ...good, links: [] }, SHA), ["the page has no CSS or JS link"]);
});

test("the version form is the one versions.py writes (12 hex digits)", () => {
  const py = readFileSync(fileURLToPath(new URL("../../../scripts/site/versions.py", import.meta.url)), "utf8");
  assert.match(py, /hexdigest\(\)\[:12\]/);
  assert.ok(VERSIONED.test("a.js?v=0123456789ab"));
  assert.ok(!VERSIONED.test("a.js?v=0123456789abc"));
  assert.ok(!VERSIONED.test("a.js?v=0123456789AB"));
});

test("the log says when the cache path was not exercised", () => {
  assert.match(cacheNote(null, SHA), /no older build cached: cache path not exercised/);
  assert.match(cacheNote(undefined, SHA), /not exercised/);
  assert.match(cacheNote(SHA, SHA), /already had this build: cache path not exercised/);
  assert.match(cacheNote("2ae69cb2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", SHA), /cache path is exercised/);
});

// CamCraftLabs#338: the use part (live-use.mjs).
const used = {
  ready: "Ready. Drop a STEP file or a SolidCraft design, or choose one.",
  checked: "sharp_corner.step: 1 problem in 4 places (score 76).",
  fixed: "sharp_corner-fixed.step: 4 corners rounded with R3.9; 4 findings gone, 0 left.",
  href: "blob:https://labs.example/0f0f",
  download: "sharp_corner-fixed.step",
  full: "wheel: zooms over the view and its buttons",
};

test("a page that loads, checks and fixes the part passes the use check", () => {
  assert.deepEqual(useProblems(used), []);
});

test("each broken step of the use check fails with its own message", () => {
  assert.match(useProblems({ ready: "The reader did not load: no WebAssembly" })[0], /checker did not load/);
  assert.match(useProblems({ ready: "" })[0], /checker did not load/);
  assert.match(useProblems({ ...used, checked: "Cannot check sharp_corner.step: bad file" })[0], /gave no result/);
  assert.match(useProblems({ ...used, fixed: "Cannot apply the fix" })[0], /did not round the corners/);
  assert.match(useProblems({ ...used, fixed: "sharp_corner-fixed.step: 4 corners rounded with R3.9; 2 findings gone, 2 left." })[0], /did not round/);
  assert.match(useProblems({ ...used, download: null })[0], /no download/);
  assert.match(useProblems({ ...used, href: "data:x" })[0], /no download/);
  assert.match(useProblems({ ...used, full: undefined, fullError: "the page scrolls" })[0], /3D view: the page scrolls/);
  for (const r of [{ ready: "x" }, { ...used, checked: "" }, { ...used, download: "x" }]) assert.equal(useProblems(r).length, 1);
});

test("the use check reads the statuses that the page writes (smoke.mjs expects the same)", () => {
  const smoke = readFileSync(fileURLToPath(new URL("./smoke.mjs", import.meta.url)), "utf8");
  assert.ok(smoke.includes("^Ready\\. Drop a STEP file or a SolidCraft design, or choose one\\.$"));
  assert.ok(smoke.includes("^sharp_corner-fixed\\.step: 4 corners rounded with R3\\.9; 4 findings gone, 0 left\\.$"));
  assert.ok(smoke.includes(`document.getElementById("fix-all").click()`));
  assert.ok(existsSync(PART), PART);
  assert.ok(READY.test(used.ready));
});

test("bad arguments stop the run before a browser starts", () => {
  const script = fileURLToPath(new URL("./live-test.mjs", import.meta.url));
  for (const args of [[], ["after", "https://example.org/x/", "--profile", "/tmp/p"], ["now", "https://example.org/", "--profile", "/tmp/p"], ["before", "x", "--profile", "/tmp/p"]]) {
    const r = spawnSync(process.execPath, [script, ...args], { encoding: "utf8", timeout: 30_000 });
    assert.notEqual(r.status, 0, args.join(" "));
    assert.match(r.stderr, /usage: node live-test.mjs/, args.join(" "));
  }
});
