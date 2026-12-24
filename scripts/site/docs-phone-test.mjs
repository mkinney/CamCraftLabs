// The translated docs on a phone, with scripts off (CamCraftLabs#1108): no sideways scrolling, the language switch and
// "Report a wrong translation" can be seen and tapped, and a copied text has no flag in it. CI runs it after the site
// build and uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/docs-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const WIDTH = 360;
const TAP = 24; // CSS px: the smallest target of WCAG 2.2, success criterion 2.5.8
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml" };
// path -> true for a translated page
const PAGES = {
  "docs/guide/de/site/guide/set-up/tools/": true,
  "docs/guide/ja/site/guide/set-up/tools/": true,
  "docs/guide/zh-CN/user-guide/work-origin/": true,
  "docs/guide/he/user-guide/work-origin/": true, // right to left, and today with the note on shop terms (#1223)
  "docs/guide/": false,
  "docs/camcraft/de/work-origin/": true,
  "docs/solidcraft/fr/guide/parameters/": true,
  "docs/review/": false,
};

// Runs in the page: what a reader sees and gets there.
function look() {
  const box = (e) => {
    const r = e.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  const article = document.querySelector("article");
  let copied = "";
  if (article) {
    getSelection().selectAllChildren(article);
    copied = getSelection().toString();
    getSelection().removeAllRanges();
  }
  return {
    wide: document.documentElement.scrollWidth,
    styled: getComputedStyle(document.querySelector("main")).overflowWrap,
    flags: [...document.querySelectorAll("a.docs-report")].filter((e) => !e.closest(".docs-table")).map(box),
    links: [...document.querySelectorAll("a.docs-report-page, .docs-langs a, .docs-langs strong")].map(box),
    headings: [...document.querySelectorAll("article :is(h1,h2,h3,h4,h5,h6)")].map(box),
    copied,
    text: article?.textContent ?? "",
  };
}

function serve(dir) {
  const root = resolve(dir);
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
    let file = normalize(join(root, path));
    if (file !== root && !file.startsWith(root + sep)) return res.writeHead(403).end();
    if (path.endsWith("/")) file = join(file, "index.html");
    try {
      const body = await readFile(file);
      res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((ok) => server.listen(0, "127.0.0.1", () => ok(server)));
}

function judge(path, seen, translated) {
  assert.equal(seen.styled, "break-word", `${path}: the page or its style did not load`);
  assert.ok(seen.wide <= WIDTH, `${path}: it scrolls sideways at ${WIDTH} px: ${seen.wide} px wide`);
  if (!translated) return;
  assert.ok(seen.links.length >= 3, `${path}: no language switch or no "Report a wrong translation"`);
  assert.ok(seen.flags.length >= 3, `${path}: ${seen.flags.length} flags`);
  for (const b of [...seen.links, ...seen.flags]) {
    assert.ok(b.width > 0 && b.left >= 0 && b.right <= WIDTH, `${path}: a link is not in view: ${JSON.stringify(b)}`);
  }
  for (const b of seen.flags) assert.ok(b.width >= TAP && b.height >= TAP, `${path}: a flag is hard to tap: ${JSON.stringify(b)}`);
  seen.headings.slice(1).forEach((h, i) =>
    assert.ok(h.top >= seen.headings[i].bottom, `${path}: headings ${i + 1} and ${i + 2} are on one line`));
  assert.ok(seen.text.includes("⚑"), `${path}: no flag in the text`);
  assert.ok(seen.copied.length > 200 && !seen.copied.includes("⚑"), `${path}: a copied text has the flag in it`);
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/docs-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  const failed = [];
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    await api.send("Emulation.setScriptExecutionDisabled", { value: true });
    await api.send("Emulation.setDeviceMetricsOverride", { width: WIDTH, height: 740, deviceScaleFactor: 2, mobile: true });
    for (const [path, translated] of Object.entries(PAGES)) {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${path}` });
      await Promise.race([loaded, sleep(15_000)]);
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression: `(${look})()`, returnByValue: true });
      const clip = { x: 0, y: 0, width: WIDTH, height: 2200, scale: 1 };
      const shot = await api.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
      await writeFile(join(out, `${path.replaceAll("/", "-")}phone.png`), Buffer.from(shot.data, "base64"));
      try {
        assert.ok(!exceptionDetails, `${path}: ${exceptionDetails?.exception?.description}`);
        judge(path, result.value, translated);
        console.log(`docs-phone: ${path} ok (${result.value.wide} px wide, ${result.value.flags.length} flags in the text)`);
      } catch (e) {
        failed.push(e.message);
      }
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
  assert.equal(failed.length, 0, failed.join("\n"));
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`docs-phone: ${e.message}`);
  process.exit(1);
});
