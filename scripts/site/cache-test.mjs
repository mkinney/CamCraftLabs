// Headless-Chrome test of the cache rules of the Labs site (CamCraftLabs#329). Original code; Node 22+.
// A local server answers like the live one: pages with the Cache-Control of scripts/site/htaccess
// ("no-cache"), every other file with the host's 30-day cache. The test opens a page, "deploys" a
// new build (new style sheet and script) into the served folder, and reloads the page the normal
// way (no cache bypass, no hard reload). Three cases:
//   - versioned links (versions.py) and pages sent no-cache: the reload shows the new build;
//   - fixed names (before #329): the reload keeps the old style sheet and script (the bug);
//   - versioned links but the page cached 30 days: the reload keeps the old page.
// The two control cases show that the test can see the bug, so a pass of the first means something.
// Usage: node scripts/site/cache-test.mjs [--chrome <path>]

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join, normalize, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const LONG = "max-age=2592000"; // the host's cache for files under a fixed name (CamCraftLabs#329)
const PAGE_RULE = /Header set Cache-Control "([^"]+)"/;
const TYPES = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript" };

// One build of a tiny tool page: build N colours the page and marks <html data-build="N">.
async function build(dir, n, versioned) {
  await writeFile(join(dir, "index.html"), '<!doctype html><html><head><link rel="stylesheet" href="style.css"><script src="app.js"></script></head><body><p>page</p></body></html>');
  await writeFile(join(dir, "style.css"), `body { background: rgb(${n === 1 ? "255, 255, 255" : "0, 0, 0"}); }`);
  await writeFile(join(dir, "app.js"), `document.documentElement.dataset.build = "${n}";`);
  if (versioned) {
    const r = spawnSync("python3", ["-I", join(HERE, "versions.py"), dir], { encoding: "utf8" });
    assert.equal(r.status, 0, `versions.py: ${r.stderr}`);
  }
}

function serve(dir, pageCache) {
  const server = createServer(async (req, res) => {
    const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^\/+/, "") || "index.html";
    const body = await readFile(join(dir, path)).catch(() => null);
    if (!body) {
      res.writeHead(404).end();
      return;
    }
    const type = TYPES[extname(path)] ?? "application/octet-stream";
    res.writeHead(200, { "content-type": type, "cache-control": type === "text/html" ? pageCache : LONG });
    res.end(body);
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok({ server, url: `http://127.0.0.1:${server.address().port}/` })));
}

async function run(chrome, { versioned, pageCache }) {
  const dir = await mkdtemp(join(tmpdir(), "labs-cache-test-"));
  const { server, url } = await serve(dir, pageCache);
  const browser = await launch(chrome);
  const { ws, api } = await connect(browser);
  try {
    const evaluate = async (expression) =>
      (await api.send("Runtime.evaluate", { expression, returnByValue: true }).catch(() => null))?.result?.value ?? null;
    // Marks the document, starts a navigation, and waits for a new document that has loaded.
    const go = async (start) => {
      await evaluate("window.__old = true");
      await start();
      for (const deadline = Date.now() + 20_000; Date.now() < deadline; await sleep(50)) {
        if ((await evaluate(`!window.__old && document.readyState === "complete" && location.href`)) === url) {
          return evaluate(`({ build: document.documentElement.dataset.build ?? null, dark: getComputedStyle(document.body).backgroundColor === "rgb(0, 0, 0)" })`);
        }
      }
      throw new Error("the page did not load in 20 s");
    };
    // A visit: open the address again, as from a link or a bookmark (not a reload of the open page).
    const visit = () => go(async () => {
      await api.send("Page.navigate", { url: "about:blank" });
      await api.send("Page.navigate", { url });
    });
    const reload = () => go(() => api.send("Page.reload", { ignoreCache: false })); // a normal reload
    await build(dir, 1, versioned);
    assert.deepEqual(await visit(), { build: "1", dark: false }, "the first build loads");
    await build(dir, 2, versioned); // the deploy
    return { visit: await visit(), reload: await reload() };
  } finally {
    ws.close();
    await close(browser);
    server.close();
    server.closeAllConnections();
    await rm(dir, { recursive: true, force: true });
  }
}

async function main() {
  // A time limit; it also keeps Node running while it waits on Chrome (as in theme-test.mjs).
  const watchdog = setTimeout(() => {
    console.error("cache test timed out");
    process.exit(1);
  }, 120_000);
  try {
    await cases();
  } finally {
    clearTimeout(watchdog);
  }
}

async function cases() {
  const at = process.argv.indexOf("--chrome");
  const chrome = findChrome(at > 0 ? process.argv[at + 1] : process.env.CHROME_PATH);
  const htaccess = await readFile(resolve(HERE, "htaccess"), "utf8");
  const pageCache = PAGE_RULE.exec(htaccess)?.[1];
  assert.ok(pageCache, "scripts/site/htaccess sets no Cache-Control for pages");

  const NEW = { build: "2", dark: true };
  const OLD = { build: "1", dark: false };
  const say = (what, r) =>
    console.log(`${what}: after a deploy, a visit shows ${r.visit.build === "2" ? "the new" : "the old"} build, a normal reload ${r.reload.build === "2" ? "the new" : "the old"} build`);

  const fixed = await run(chrome, { versioned: true, pageCache });
  say(`versioned links, pages "${pageCache}" (the site now)`, fixed);
  assert.deepEqual(fixed, { visit: NEW, reload: NEW }, "a deploy must be picked up without a hard reload");

  const bug = await run(chrome, { versioned: false, pageCache });
  say("control, fixed names (the bug of #329)", bug);
  assert.deepEqual(bug, { visit: OLD, reload: OLD }, "control: under a fixed name the browser keeps the old style sheet and script");

  const stalePage = await run(chrome, { versioned: true, pageCache: LONG });
  say("control, versioned links but pages cached 30 days", stalePage);
  assert.deepEqual(stalePage.visit, OLD, "control: a visit takes the long-cached page, which names the old files");

  console.log("cache test passed");
}

main().catch((e) => {
  console.error(`cache test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
