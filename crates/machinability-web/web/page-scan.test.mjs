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
// (CamCraftLabs#429), and the same policy. Its design reader is this page's folder on the site
// (CamCraftLabs#430), and no other import passes.
test("the moldability page passes with link.js, design-file.js and the link policy, and not without them", async () => {
  const mold = join(web, "../../moldability-web");
  const sh = await readFile(join(mold, "build.sh"), "utf8");
  const own = [...sh.matchAll(/"\$here"\/web\/(\S+)/g)].map((m) => m[1]);
  const shared = sh.match(/^for f in ([a-z0-9 -]+); do$/m)[1].split(" ").map((f) => `${f}.js`);
  const site = await mkdtemp(join(tmpdir(), "page-scan-"));
  const dir = join(site, "moldability");
  const reader = "../machinability/design-reader/";
  try {
    await mkdir(dir);
    for (const f of own) await cp(join(mold, "web", f), join(dir, f));
    for (const f of shared) await cp(join(web, f), join(dir, f));
    await checkNoRequests(dir, { reader });
    await assert.rejects(checkNoRequests(dir), /design-file\.js/, "the import of another folder fails");
    for (const f of ["link.js", "design-file.js"]) {
      const js = await readFile(join(dir, f));
      await rm(join(dir, f));
      await assert.rejects(checkNoRequests(dir, { reader }), { message: new RegExp(`${f} is in the build`) });
      await writeFile(join(dir, f), js);
    }
    // The scripts of the reader beside the page are scanned too.
    await mkdir(join(dir, reader), { recursive: true });
    await writeFile(join(dir, reader, "engine.js"), 'fetch("https://example.com/");\n');
    await assert.rejects(checkNoRequests(dir, { reader }), /design-reader\/engine\.js/);
    await writeFile(join(dir, reader, "engine.js"), "");
    const page = join(dir, "index.html");
    const html = await readFile(page, "utf8");
    const loose = html.replace("script-src 'self'", "script-src 'self' https:");
    assert.notEqual(loose, html);
    await writeFile(page, loose);
    await assert.rejects(checkNoRequests(dir, { reader }), { name: "AssertionError" });
  } finally {
    await rm(site, { recursive: true, force: true });
  }
});

test("a script that is new in the build is scanned too", async () => {
  await assert.rejects(scan((dir) => writeFile(join(dir, "new.js"), 'navigator.sendBeacon("/x");\n')), /new\.js/);
});
