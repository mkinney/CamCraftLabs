// The static checks of the built page for test.mjs (CamCraftLabs#97): its promises (no upload, no
// tracking) and its notices, read from the files of the build folder. Moved out of test.mjs,
// so that file stays under 400 lines. Node 20 or later, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

// The page makes no request except to its own files and, in link.js only, for the link that the person
// gives (CamCraftLabs#429): the policy allows https for that one request, so this scan holds the rest.
// dir: the build folder (the machinability or the moldability page, CamCraftLabs#428; both take a
// link). links: false for a page that takes no link: its policy allows its own files only, and it
// ships no link.js. designs: false for a page that reads no SolidCraft designs (moldability,
// CamCraftLabs#430): it ships no design-file.js and no design reader.
export async function checkNoRequests(dir, { links = true, designs = true } = {}) {
  const html = await readFile(join(dir, "index.html"), "utf8");
  // The real policy is the content of the CSP meta tag (not a comment), and it is exactly this.
  const stripped = html.replace(/<!--[\s\S]*?-->/g, "");
  const metas = [...stripped.matchAll(/<meta\s+http-equiv="Content-Security-Policy"\s+content="([^"]*)"\s*>/gi)];
  assert.equal(metas.length, 1, "one CSP meta tag");
  assert.equal(
    metas[0][1],
    `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src data:; connect-src 'self'${links ? " https:" : ""}; form-action 'none'; base-uri 'none'`,
  );
  // Only anchors may point outside; no script, link, img, iframe, form or style import.
  for (const m of stripped.matchAll(/<(script|link|img|iframe|form|source|embed|object)\b[^>]*>/gi)) {
    assert.doesNotMatch(m[0], /(https?:)?\/\//i, m[0]);
  }
  // The page's scripts: no network call except fetch of a plain relative file, no URL in a
  // variable, no image or beacon, no dynamic code. The one image source is svgUrl(), a data: URL
  // of a picture that the analysis drew (CamCraftLabs#269).
  // Every script of the build folder, so a new one cannot be left out (page-scan.test.mjs).
  const scripts = (await readdir(dir)).filter((f) => /\.m?js$/.test(f)).sort();
  assert.ok(scripts.includes("app.js"), "app.js is in the build");
  for (const [f, ships] of [["link.js", links], ["design-file.js", designs]]) {
    assert.equal(scripts.includes(f), ships, `${f} is ${ships ? "" : "not "}in the build`);
  }
  for (const name of scripts) {
    let js = await readFile(join(dir, name), "utf8");
    // The one dynamic import is the design reader of this folder, by its fixed name (CamCraftLabs#430).
    if (name === "design-file.js") js = js.replace('import("./design-reader/design.js")', "");
    assert.doesNotMatch(
      js,
      /XMLHttpRequest|sendBeacon|WebSocket|EventSource|new Image|importScripts|import\(|innerHTML|insertAdjacentHTML|document\.write|eval\(|new Function|navigator\[|window\.open|\.assign\(|location\.(href\s*=|replace\()|location\s*=[^=]|\.src\s*=(?!\s*svgUrl\()|setAttribute\(\s*["'`](src|href)|\.href\s*=\s*["'`]?(https?:|\/\/)/,
      name,
    );
    for (const m of js.matchAll(/const svgUrl = [^\n]*/g)) {
      assert.match(m[0], /^const svgUrl = \(svg\) => `data:image\/svg\+xml;charset=utf-8,\$\{encodeURIComponent\(svg\)\}`;$/, m[0]);
    }
    if (name === "link.js") {
      // One request: a plain GET with no cookies and no referrer, nothing sent. Its only fixed
      // addresses are GitHub's raw files and the Workshop's public index.
      assert.deepEqual([...js.matchAll(/\bfetch\(([^)]*)\)/g)].map((m) => m[1]), ["url, PUBLIC"], "link.js: one fetch");
      assert.match(js, /^const PUBLIC = \{ credentials: "omit", referrerPolicy: "no-referrer" \};$/m);
      assert.doesNotMatch(js, /\b(method|body|headers)\s*:/, "link.js sends nothing");
      const hosts = [...js.matchAll(/https?:\/\/([^/`"\s]+)/g)].map((m) => m[1]).sort();
      assert.deepEqual(hosts, ["raw.githubusercontent.com", "workshop.solidcraft.io"], "link.js: its fixed addresses");
      continue;
    }
    for (const m of js.matchAll(/fetch\(([^)]*)\)/g)) {
      // A plain relative file, with at most the cache mode (CamCraftLabs#328).
      assert.match(m[1], /^\s*"[A-Za-z0-9_.-]+"\s*(,\s*\{\s*cache:\s*"no-cache"\s*\}\s*)?$/, `${name}: fetch of a relative file only: ${m[0]}`);
    }
    assert.doesNotMatch(js, /https?:\/\//, `${name}: no external URL`);
  }
  await checkReader(join(dir, "design-reader"));
}

// The scripts of the design reader (CamCraftLabs#430): the page's policy would let them ask any https
// site, so none may name one, or send anything. Their fetches take an address made from their own.
// The folder is missing only in page-scan.test.mjs; test-designs.mjs fails on a build without it.
async function checkReader(dir) {
  const files = await readdir(dir).catch(() => []);
  for (const name of files.filter((f) => /\.m?js$/.test(f))) {
    const js = await readFile(join(dir, name), "utf8");
    assert.doesNotMatch(js, /https?:\/\/|XMLHttpRequest|sendBeacon|WebSocket|EventSource|eval\(|new Function/, `design-reader/${name}: no other site`);
  }
}

// The page text has the clean-room, no-affiliation, advice and privacy notices.
export async function checkNotices(dir) {
  const html = await readFile(join(dir, "index.html"), "utf8");
  assert.match(html, /Your file stays on your computer/);
  assert.match(html, /Findings are advice, not a guarantee/);
  assert.match(html, /Not affiliated with any CAD, CAM or design-for-manufacturing vendor/);
  assert.match(html, /Nothing comes from the code, rules or output of other CAD, CAM or design-for-manufacturing software/);
}
