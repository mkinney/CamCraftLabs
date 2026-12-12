// Tests of the page scan (CamCraftLabs#429): the page's policy allows https requests, so the scan
// must read every script that build.sh ships, not a list that a new script can be missing from.
// Node 20 or later, no packages. Usage: node --test crates/machinability-web/web/page-scan.test.mjs

import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { checkNoRequests } from "./page-scan.mjs";

const web = dirname(fileURLToPath(import.meta.url));
const build = await readFile(join(web, "../build.sh"), "utf8");
const shipped = [...build.matchAll(/"\$here"\/web\/(\S+)/g)].map((m) => m[1]);
const scripts = shipped.filter((f) => f.endsWith(".js"));

// A copy of the files that build.sh ships; change: what to do to it before the scan.
async function scan(change = async () => {}) {
  const dir = await mkdtemp(join(tmpdir(), "page-scan-"));
  try {
    for (const f of shipped) await cp(join(web, f), join(dir, f));
    await change(dir);
    await checkNoRequests(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

test("the shipped scripts pass the scan", async () => {
  assert.ok(scripts.includes("link.js") && scripts.includes("intent.js"), scripts.join(" "));
  await scan();
});

test("a request to another site in any shipped script fails the scan", async () => {
  for (const f of scripts) {
    const leak = async (dir) => writeFile(join(dir, f), `${await readFile(join(dir, f), "utf8")}\nfetch("https://example.com/");\n`);
    await assert.rejects(scan(leak), { name: "AssertionError" }, f);
  }
});

test("the scripts of the design reader are scanned too (CamCraftLabs#430)", async () => {
  const reader = (js) => async (dir) => {
    await mkdir(join(dir, "design-reader"));
    await writeFile(join(dir, "design-reader", "engine.js"), js);
  };
  await scan(reader("fetch(new URL(name, import.meta.url));\n"));
  await assert.rejects(scan(reader('fetch("https://example.com/");\n')), /design-reader\/engine\.js/);
});

// The moldability page (CamCraftLabs#428) ships this page's shared scripts, link.js among them
// (CamCraftLabs#429), and the same policy; it reads no designs yet (CamCraftLabs#430).
test("the moldability page passes with link.js and the link policy, not without them, and not with design-file.js", async () => {
  const mold = join(web, "../../moldability-web");
  const sh = await readFile(join(mold, "build.sh"), "utf8");
  const own = [...sh.matchAll(/"\$here"\/web\/(\S+)/g)].map((m) => m[1]);
  const shared = sh.match(/^for f in ([a-z -]+); do$/m)[1].split(" ").map((f) => `${f}.js`);
  assert.ok(shared.includes("link.js"), "build.sh copies link.js");
  const dir = await mkdtemp(join(tmpdir(), "page-scan-"));
  try {
    for (const f of own) await cp(join(mold, "web", f), join(dir, f));
    for (const f of shared) await cp(join(web, f), join(dir, f));
    await checkNoRequests(dir, { designs: false });
    await cp(join(web, "design-file.js"), join(dir, "design-file.js"));
    await assert.rejects(checkNoRequests(dir, { designs: false }), /design-file\.js is not in the build/);
    await rm(join(dir, "design-file.js"));
    await assert.rejects(checkNoRequests(dir, { links: false, designs: false }), { name: "AssertionError" });
    await rm(join(dir, "link.js"));
    await assert.rejects(checkNoRequests(dir, { designs: false }), /link\.js is in the build/);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("a script that is new in the build is scanned too", async () => {
  await assert.rejects(scan((dir) => writeFile(join(dir, "new.js"), 'navigator.sendBeacon("/x");\n')), /new\.js/);
});
