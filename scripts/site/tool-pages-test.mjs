// The pages of nc2sc and pdf2sc at their address on the Labs site, in headless Chrome (CamCraftLabs#1425): served with
// the headers of Cloudflare Pages (_headers), each page opens its example, saves, and opens what was saved again. Nothing
// is blocked by the page's policy and no request goes elsewhere. The shared menu works, the light and dark choice
// reaches the page, and on a phone the menu does not push the work area away. The pages' own repositories test the rest.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/tool-pages-test.mjs <staged-pages-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";
import { drawingRoom } from "./drawing-room.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript",
  ".wasm": "application/wasm", ".svg": "image/svg+xml", ".pdf": "application/pdf", ".json": "application/json" };
const BAR = 88; // px: the folded menu, its button on a line of its own (CamCraftLabs#1457)

// The rules of a _headers file, applied in file order as Pages does: "! Name" takes a header away again.
export function headersFor(text, path) {
  const out = {};
  let on = false;
  for (const line of text.split("\n")) {
    if (!line.trim() || line.startsWith("#")) continue;
    if (!/^\s/.test(line)) on = new RegExp(`^${line.trim().split("*").map((p) => p.replace(/[.+?^${}()|[\]\\]/g, "\\$&")).join(".*")}$`).test(path);
    else if (on && line.trim().startsWith("!")) delete out[line.trim().slice(1).trim().toLowerCase()];
    else if (on) {
      const [name, ...value] = line.trim().split(":");
      const key = name.toLowerCase();
      out[key] = out[key] && key !== "content-type" ? `${out[key]}, ${value.join(":").trim()}` : value.join(":").trim();
    }
  }
  return out;
}

async function serve(dir, log) {
  const root = resolve(dir);
  const rules = await readFile(join(root, "_headers"), "utf8");
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
    log.push(`${req.method} ${path}`);
    let file = normalize(join(root, path));
    if (file !== root && !file.startsWith(root + sep)) return res.writeHead(403).end();
    if (path.endsWith("/")) file = join(file, "index.html");
    try {
      const body = await readFile(file);
      res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream", "x-content-type-options": "nosniff",
        "referrer-policy": "strict-origin-when-cross-origin", ...headersFor(rules, path) }).end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok(server)));
}

async function hands(browser, base, out, log) {
  const { ws, api } = await connect(browser);
  const errors = [];
  const elsewhere = [];
  api.on((m) => {
    if (m.method === "Runtime.exceptionThrown" || (m.method === "Log.entryAdded" && m.params.entry.level === "error")) errors.push(JSON.stringify(m.params).slice(0, 400));
    const url = m.method === "Network.requestWillBeSent" ? m.params.request.url : base;
    if (!url.startsWith(base) && !url.startsWith("blob:")) elsewhere.push(url);
  });
  for (const domain of ["Page", "Runtime", "Log", "Network", "DOM"]) await api.send(`${domain}.enable`);
  await api.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: out });
  await api.send("Page.addScriptToEvaluateOnNewDocument", {
    source: "window.blocked = []; document.addEventListener('securitypolicyviolation', (e) => window.blocked.push(e.violatedDirective + ' ' + e.blockedURI));",
  });
  const run = async (expression) => {
    const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
    return result.value;
  };
  const h = { ws, api, run, out, base, log };
  h.until = async (expression, what) => {
    for (const end = Date.now() + 60_000; Date.now() < end; await sleep(100)) if (await run(expression)) return;
    throw new Error(`${what}: not in 60 s; the page says: ${await run("document.getElementById('status')?.textContent")}`);
  };
  h.says = (text) => h.until(`!!document.getElementById("status")?.textContent.includes(${JSON.stringify(text)})`, text);
  h.click = (selector) => run(`document.querySelector(${JSON.stringify(selector)}).click()`);
  h.size = (width, height) => api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width < 600 });
  h.box = (selector) => run(`(({ top, bottom, height }) => ({ top, bottom, height }))(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`);
  h.frames = () => run("new Promise((ok) => { let n = 6; const next = () => (n-- ? requestAnimationFrame(next) : ok()); next(); })");
  h.open = async (tool) => {
    await api.send("Page.navigate", { url: `${base}${tool}/` });
    await h.says("Ready.");
  };
  h.choose = async (...files) => {
    const { root } = await api.send("DOM.getDocument");
    const { nodeId } = await api.send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" });
    await api.send("DOM.setFileInputFiles", { nodeId, files });
  };
  h.picture = async (name) => {
    await sleep(500);
    const shot = await api.send("Page.captureScreenshot", { format: "png" });
    await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
  };
  h.saved = async (selector, name) => {
    await rm(join(out, name), { force: true });
    await h.click(selector);
    for (let i = 0, last = -1; i < 300; i += 1, await sleep(200)) {
      const size = await stat(join(out, name)).then((s) => s.size, () => 0);
      if (size && size === last) return readFile(join(out, name), "utf8");
      last = size;
    }
    throw new Error(`${name} was not saved`);
  };
  // The name of the file whose name ends so, when a tool calls it after its drawing: it says how, and may change it.
  h.savedAs = async (selector, end) => {
    const those = async () => (await readdir(out)).filter((f) => f.endsWith(end));
    for (const f of await those()) await rm(join(out, f));
    await h.click(selector);
    for (let i = 0; i < 300; i += 1, await sleep(200)) {
      const [name] = await those();
      const sizes = name ? [await stat(join(out, name)), await sleep(200), await stat(join(out, name))] : [];
      if (name && sizes[0].size && sizes[0].size === sizes[2].size) return name;
    }
    throw new Error(`no file *${end} was saved`);
  };
  h.quiet = async () => {
    assert.deepEqual(await run("window.blocked"), [], "blocked by the policy");
    assert.deepEqual(errors, [], "errors of the page");
    assert.deepEqual(elsewhere, [], "requests to another site");
  };
  return h;
}

// The menu: this tool is marked, the others are one press away, and its theme button reaches the page.
async function menu(h, tool) {
  assert.equal(await h.run(`document.querySelector('#labs-tools [aria-current="page"]')?.textContent`), tool);
  assert.ok((await h.run(`document.querySelectorAll('#labs-tools a[href^="../"]').length`)) >= 10);
  const back = () => h.run("getComputedStyle(document.body).backgroundColor");
  const before = await back();
  await h.click("#labs-theme");
  assert.notEqual(await back(), before, "the theme button changes the page, not only the bar");
  await h.picture(`${tool}-dark`);
  await h.click("#labs-theme");
  assert.equal(await back(), before);
}

async function onPhone(h, tool) {
  await h.size(390, 844);
  await h.run("scrollTo(0, 0)");
  await h.picture(`${tool}-phone`);
  const wide = await h.run("document.documentElement.scrollWidth");
  assert.ok(wide <= 390, `${tool}: ${wide} px wide on a phone`);
  const [bar, main] = [await h.box("#labs-bar"), await h.box("main")];
  assert.ok(bar.height <= BAR && main.top <= BAR, `${tool}: the menu takes ${bar.height} px, the page starts at ${main.top}`);
  await h.click("#labs-menu");
  assert.ok((await h.box("#labs-tools")).height > 100, "the menu opens");
  assert.deepEqual(await h.box("main"), main, `${tool}: the open menu moves the page`);
  await h.picture(`${tool}-phone-menu`);
  await h.click("#labs-menu");
  await h.size(1280, 900);
}

const TOOLS = {
  async nc2sc(h) {
    await h.click("#demo");
    await h.says("Converted part4-cut.nc");
    await h.picture("nc2sc");
    const design = JSON.parse(await h.saved("#save-design", "part4-cut.sc"));
    assert.ok(design.timeline_groups.length > 0);
    await h.open("nc2sc");
    const own = join(h.out, "own.nc");
    await writeFile(own, "G21 G90\nT1 M6\nS1000 M3\nG0 X0. Y0. Z5.\nG1 Z-2. F100.\nX30.\nM30\n");
    await h.run(`{ document.getElementById("control").value = "linuxcnc"; document.getElementById("tools").value = "1 flat 6"; }`);
    await h.choose(own);
    await h.says("own.nc");
    await h.click("#convert");
    await h.says("Converted own.nc");
  },
  async pdf2sc(h) {
    const shown = `!document.getElementById("work").hidden`;
    await h.click("#example");
    await h.until(shown, "the example opens");
    await h.picture("pdf2sc");
    await h.frames();
    const view = await h.box("#view");
    assert.ok(view.top >= 0 && view.bottom <= 900, `the drawing is not whole in the window: ${JSON.stringify(view)}`);
    await h.size(390, 844);
    await h.run("scrollTo(0, 0)");
    const small = await h.box("#view");
    assert.ok(small.bottom <= 844, `the drawing is not whole on a phone: ${JSON.stringify(small)}`);
    await h.picture("pdf2sc-phone-work");
    await h.size(1280, 900);
    await drawingRoom(h);
    await h.click('[data-step="3"]');
    const work = join(h.out, await h.savedAs("#save-work", ".pdf2sc.json"));
    assert.match(JSON.parse(await readFile(work, "utf8")).drawing.sha256, /^[0-9a-f]{64}$/);
    const sent = h.log.length;
    await sleep(300);
    assert.equal(h.log.length, sent, "no request after loading");
    await h.quiet();
    await h.api.send("Page.navigate", { url: "about:blank" }); // leaves the page as a visitor does
    await h.open("pdf2sc");
    await writeFile(join(h.out, "example.pdf"), await readFile(join(h.dir, "pdf2sc", "example.pdf")));
    await h.choose(work, join(h.out, "example.pdf"));
    await h.until(shown, "the saved work opens again");
  },
};

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome").map((p) => resolve(p));
  assert.ok(dir && out, "usage: node scripts/site/tool-pages-test.mjs <staged-pages-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const log = [];
  const server = await serve(dir, log);
  try {
    for (const [tool, use] of Object.entries(TOOLS)) {
      const source = JSON.parse(await readFile(join(dir, tool, "labs-source.json"), "utf8"));
      if (source.stand_in) {
        console.log(`::warning::${tool}: not tested, this build has a stand-in: ${source.stand_in}`);
        continue;
      }
      const browser = await launch(findChrome(given));
      try {
        const h = Object.assign(await hands(browser, `http://127.0.0.1:${server.address().port}/`, out, log), { dir });
        await h.size(1280, 900);
        await h.open(tool);
        await menu(h, tool);
        await onPhone(h, tool);
        await use(h).catch(async (e) => {
          await h.picture(`${tool}-failed`);
          throw e;
        });
        await h.quiet();
        h.ws.close();
        console.log(`tool-pages: ${tool} at ${source.commit}: ok`);
      } finally {
        await close(browser);
      }
    }
  } finally {
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`tool-pages: ${e.stack}`);
  process.exit(1);
});
