// A visitor who opens a tool page while Cloudflare Pages takes a new version of it (CamCraftLabs#1530), in headless
// Chrome. In that minute index.html and app.js are new and save.js still comes from the build before. Then the deploy is
// done and the visitor opens the page again, the normal way. Two cases:
//   - the staged site (pages.py stage: a folder for each version, asked for each time): the page works;
//   - control, the layout before #1530 (one folder, kept for a year): the page stays broken. It shows that the test
//     can see the fault.
// The server also sends the headers of _headers with a "not found", the worst that Pages could do.
// Original code over headless Chrome's DevTools protocol; Node 22+ and python3.
//
// Usage: node scripts/site/tool-update-test.mjs [--chrome <path>]

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";
import { headersFor } from "./headers-for.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const TYPES = { ".html": "text/html", ".js": "text/javascript" };
const OLD = "a".repeat(40);
const NEW = "b".repeat(40);

// One build of a small site with a taken page; the new one needs an export that the old save.js does not have.
async function build(root, commit) {
  const v = `?v=${commit.slice(0, 12)}`;
  const name = commit === NEW ? "stem" : "plain";
  const site = join(root, commit, "site");
  await mkdir(join(site, "nc2sc"), { recursive: true });
  const put = (file, text) => writeFile(join(site, file), text);
  await put("index.html", "<!doctype html><title>Labs</title>");
  await put("nc2sc/labs-source.json", JSON.stringify({ commit }));
  await put("nc2sc/index.html", `<!doctype html><html><head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; base-uri 'none'"><title>x</title></head><body><script type="module" src="app.js${v}"></script></body></html>`);
  await put("nc2sc/app.js", `import { ${name} } from "./save.js${v}";\ndocument.documentElement.dataset.shows = ${name};\n`);
  await put("nc2sc/save.js", `export const ${name} = "${name}";\n`);
  const staged = join(root, commit, "pages");
  const r = spawnSync("python3", ["-I", join(HERE, "pages.py"), "stage", site, staged], { encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
  return { site, staged };
}

// What three visits show: before the deploy, while it spreads, and after it.
async function visits(chrome, before, after, rules) {
  let dirFor = () => before;
  const server = createServer(async (req, res) => {
    const path = new URL(req.url, "http://x").pathname;
    const file = path.endsWith("/") ? `${path}index.html` : path;
    const body = await readFile(join(dirFor(path), file)).catch(() => null);
    res.writeHead(body ? 200 : 404, { "content-type": TYPES[extname(file)] ?? "text/plain", ...headersFor(rules, path) }).end(body);
  });
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  const browser = await launch(chrome);
  const { ws, api } = await connect(browser);
  try {
    const url = `http://127.0.0.1:${server.address().port}/nc2sc/`;
    const value = async (expression) => (await api.send("Runtime.evaluate", { expression, returnByValue: true })).result.value;
    // What the page shows, "" when its script did not run (a module runs, or fails, before the page is complete).
    const visit = async () => {
      await api.send("Page.navigate", { url: "about:blank" });
      await api.send("Page.navigate", { url });
      for (const end = Date.now() + 20_000; Date.now() < end; await sleep(50)) {
        if (await value(`location.href === ${JSON.stringify(url)} && document.readyState === "complete"`)) return value(`document.documentElement.dataset.shows ?? ""`);
      }
      throw new Error("the page did not load in 20 s");
    };
    const shown = [await visit()];
    dirFor = (path) => (path.endsWith("/save.js") ? before : after);
    shown.push(await visit());
    dirFor = () => after;
    shown.push(await visit());
    return shown;
  } finally {
    ws.close();
    await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

async function main() {
  const at = process.argv.indexOf("--chrome");
  const chrome = findChrome(at > 0 ? process.argv[at + 1] : process.env.CHROME_PATH);
  const root = await mkdtemp(join(tmpdir(), "labs-tool-update-"));
  try {
    const [before, after] = [await build(root, OLD), await build(root, NEW)];
    const rules = await readFile(join(after.staged, "_headers"), "utf8");
    const now = await visits(chrome, before.staged, after.staged, rules);
    assert.deepEqual(now, ["plain", "", "stem"], "the page works again as soon as the deploy is done");

    const year = rules.replace(/^\/nc2sc\/\*\n(?:[ \t].*\n)+/m, "");
    assert.notEqual(year, rules, "_headers has a rule for /nc2sc/*");
    const control = await visits(chrome, before.site, after.site, year);
    assert.deepEqual(control, ["plain", "", ""], "control: with one folder and a year's cache the page stays broken");
    console.log("tool update test passed: the page works after the deploy; in the layout before #1530 it stays broken");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

const watchdog = setTimeout(() => {
  console.error("tool update test timed out");
  process.exit(1);
}, 120_000);
main().catch((e) => {
  console.error(`tool update test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
}).finally(() => clearTimeout(watchdog));
