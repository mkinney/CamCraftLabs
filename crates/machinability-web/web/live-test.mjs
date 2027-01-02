// Live check of the deployed machinability page in headless Chrome (CamCraftLabs#329). Original code.
// It runs twice with the same browser profile, so the second run has the disk cache of the first,
// as a person's browser does:
//   before  opens the live page before a deploy (the old build) and notes its build commit;
//   after   opens it again after the deploy with a normal load (no cache bypass, no hard reload) and
//           checks that the page is the new build (the link of the build commit at its end holds --commit), that
//           every relative CSS and JS link of the page carries its content version (?v=<12 hex>), and
//           that the Light and Dark buttons switch the colours of the page (the bug of #329: new
//           buttons over an old cached style sheet that had no theme colours). It also uses the page
//           (CamCraftLabs#338, live-use.mjs): the WebAssembly checker loads, a test part is checked
//           and "Apply fix" rounds its corners.
// "before" never fails: a page that does not load before the deploy must not block the deploy.
// Usage: node live-test.mjs before|after <page-url> --profile <dir> [--commit <sha>] [--chrome <path>]

import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";
import { checkUse, useProblems } from "./live-use.mjs";

export const VERSIONED = /\?v=[0-9a-f]{12}$/;

// The page-side facts: build commit, the relative CSS and JS links, theme and background brightness.
const FACTS = `(() => {
  const lum = (s) => {
    const p = /rgba?\\(([^)]+)\\)/.exec(s ?? "")?.[1].split(/[\\s,/]+/).filter(Boolean).map(Number) ?? [255, 255, 255];
    const f = (c) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
    return 0.2126 * f(p[0]) + 0.7152 * f(p[1]) + 0.0722 * f(p[2]);
  };
  const rel = (v) => v && !/^[a-z][a-z0-9+.-]*:|^\\/\\//i.test(v) && !v.startsWith("/");
  const links = [...document.querySelectorAll('link[rel="stylesheet"][href], script[src]')]
    .map((e) => e.getAttribute("href") ?? e.getAttribute("src")).filter(rel);
  const r = document.documentElement;
  return {
    commit: document.querySelector(".labs-build a")?.href.split("/").pop() ?? null,
    links,
    buttons: [...document.querySelectorAll("#theme button")].map((b) => b.value),
    effective: r.dataset.themeEffective ?? null,
    background: lum(getComputedStyle(document.body).backgroundColor),
  };
})()`;

function args(argv) {
  const out = { phase: argv[0], url: argv[1], profile: null, commit: null, chrome: process.env.CHROME_PATH ?? null };
  for (let i = 2; i < argv.length; i += 1) {
    if (argv[i] === "--profile") out.profile = resolve(argv[++i]);
    else if (argv[i] === "--commit") out.commit = argv[++i];
    else if (argv[i] === "--chrome") out.chrome = argv[++i];
    else throw new Error(`unknown argument: ${argv[i]}`);
  }
  const usage = "usage: node live-test.mjs before|after <page-url> --profile <dir> [--commit <sha>] [--chrome <path>]";
  assert.ok(["before", "after"].includes(out.phase) && /^https?:\/\//.test(out.url ?? "") && out.profile, usage);
  assert.ok(out.phase === "before" || /^[0-9a-f]{7,40}$/.test(out.commit ?? ""), `after needs --commit <sha>; ${usage}`);
  return out;
}

// The findings of the "after" run; an empty list is a pass. Exported for live-test.test.mjs.
export function problems(facts, commit) {
  const bad = [];
  if (facts.commit !== commit) bad.push(`the page is build ${facts.commit ?? "(no build commit)"}, not ${commit}: an older page was shown`);
  for (const l of facts.links) if (!VERSIONED.test(l)) bad.push(`link without a content version: ${l}`);
  if (facts.links.length === 0) bad.push("the page has no CSS or JS link");
  return bad;
}

// What the "after" run says about the cache path: it is tested only when the browser held an older
// build before the deploy. Not a failure (a re-run of the same commit is fine), but the log says so.
// Exported for live-test.test.mjs.
export function cacheNote(beforeCommit, commit) {
  if (!beforeCommit) return "no older build cached: cache path not exercised";
  if (beforeCommit === commit) return "the browser already had this build: cache path not exercised";
  return "an older build was cached: the cache path is exercised";
}

async function run(a) {
  const browser = await launch(findChrome(a.chrome), a.profile);
  const { ws, api } = await connect(browser);
  const errors = [];
  const responses = [];
  try {
    api.on((m) => {
      if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
      if (m.method === "Network.responseReceived") {
        const r = m.params.response;
        responses.push({ type: m.params.type, url: r.url, status: r.status, cached: Boolean(r.fromDiskCache || r.fromMemoryCache) });
      }
    });
    await api.send("Runtime.enable");
    await api.send("Network.enable");
    const evaluate = async (expression) => {
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (r.exceptionDetails) throw new Error(`in page: ${r.exceptionDetails.text}`);
      return r.result?.value ?? null;
    };
    // A normal navigation: Chrome uses its cache as the headers allow, like a person opening the page.
    await api.send("Page.navigate", { url: a.url });
    let facts = null;
    for (const deadline = Date.now() + 60_000; Date.now() < deadline; await sleep(200)) {
      // The browser starts on about:blank: wait for the page itself, loaded.
      const at = await evaluate(`document.readyState === "complete" ? location.href : ""`).catch(() => "");
      if (at && at.startsWith(a.url.split("#")[0].split("?")[0])) {
        facts = await evaluate(FACTS);
        break;
      }
    }
    assert.ok(facts, `${a.url}: the page did not load in 60 s`);
    const doc = responses.find((r) => r.type === "Document");
    const assets = responses.filter((r) => r.type !== "Document");
    const fromCache = assets.filter((r) => r.cached).length;
    console.log(`${a.phase}: build ${facts.commit}; page HTTP ${doc?.status ?? "?"}${doc?.cached ? " from the cache" : " from the server"}; ${assets.length} files, ${fromCache} from the cache`);
    const note = join(a.profile, "live-before.json");
    if (a.phase === "before") {
      await writeFile(note, JSON.stringify({ commit: facts.commit }), "utf8");
      return [];
    }
    const before = JSON.parse(await readFile(note, "utf8").catch(() => "{}"));
    console.log(`before the deploy this browser had build ${before.commit ?? "(none)"}; now ${facts.commit}, with a normal load (${cacheNote(before.commit, a.commit)})`);
    const bad = problems(facts, a.commit);
    // CamCraftLabs#338: the page works, not only loads: the checker, a check and "Apply fix".
    const use = await checkUse(api, evaluate);
    console.log(`use: ${use.ready}; ${use.checked ?? "-"}; ${use.fixed ?? "-"}; ${use.full ?? "-"}`);
    bad.push(...useProblems(use));
    // The toggle against the system setting, so each button must change the colours itself.
    const system = (scheme) => api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    for (const [scheme, value] of [["dark", "light"], ["light", "dark"]]) {
      await system(scheme);
      if (!facts.buttons.includes(value)) {
        bad.push(`no ${value} button on the page`);
        continue;
      }
      await evaluate(`document.querySelector('#theme button[value="${value}"]').click()`);
      await sleep(300);
      const f = await evaluate(FACTS);
      const dark = f.background < 0.2;
      console.log(`system ${scheme}, ${value} clicked: theme ${f.effective}, page background ${dark ? "dark" : "light"} (luminance ${f.background.toFixed(3)})`);
      if (f.effective !== value || dark !== (value === "dark")) bad.push(`${value} under a ${scheme} system: theme ${f.effective}, background ${dark ? "dark" : "light"}`);
    }
    await evaluate(`document.querySelector('#theme button[value="auto"]')?.click()`);
    for (const e of errors) bad.push(`uncaught error on the page: ${e}`);
    return bad;
  } finally {
    ws.close();
    await close(browser);
  }
}

async function main() {
  const a = args(process.argv.slice(2));
  let bad;
  try {
    bad = await run(a);
  } catch (e) {
    if (a.phase === "before") {
      console.log(`before: no snapshot of the old page (${e?.message ?? e}); the deploy goes on`);
      return;
    }
    throw e;
  }
  for (const b of bad) console.error(`live: ${b}`);
  if (bad.length) {
    process.exitCode = 1;
    console.error("live test failed");
  } else if (a.phase === "after") console.log("live test passed: a normal load shows the new build, the checker checks and fixes a part, and Light and Dark switch the colours");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  // A time limit; it also keeps Node running while it waits on Chrome (as in theme-test.mjs).
  const watchdog = setTimeout(() => {
    console.error(`live test (${process.argv[2]}) timed out`);
    process.exit(process.argv[2] === "before" ? 0 : 1);
  }, 360_000);
  main().finally(() => clearTimeout(watchdog)).catch((e) => {
    console.error(`live test failed: ${e?.stack ?? e}`);
    process.exitCode = 1;
  });
}
