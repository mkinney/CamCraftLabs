// The page of the SolidCraft plugins and the menu in headless Chrome (CamCraftLabs#1258): at 390 and 1200 px, light and
// dark, the page does not scroll sideways, its pictures load, its text has enough contrast, and the open menu of a phone
// leaves the page in view. CI runs it after the site build and uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/plugins-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".png": "image/png" };
const PHONE = { width: 390, height: 844 };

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

// Runs in the page: its width, its pictures, the text under 4.5:1 (WCAG AA) and the links of the menu that are seen.
async function look() {
  const images = [...document.querySelectorAll(".plugin img")];
  for (const i of images) i.loading = "eager";
  await Promise.all(images.map((i) => i.decode().catch(() => {})));
  const rgb = (c) => (c.match(/[\d.]+/g) ?? []).map(Number);
  const light = (c) => {
    const [r, g, b] = c.slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const behind = (e) => {
    for (let p = e; p; p = p.parentElement) {
      const c = rgb(getComputedStyle(p).backgroundColor);
      if (c.length === 3 || c[3] > 0) return c;
    }
    return [255, 255, 255];
  };
  const seen = (e) => e.getBoundingClientRect().height > 0;
  const faint = [...document.querySelectorAll(".plugins-page p, .plugins-page a, .plugins-page h2, .plugin figcaption, .labs-group-name")]
    .filter(seen)
    .filter((e) => {
      const [a, b] = [light(rgb(getComputedStyle(e).color)), light(behind(e))].sort((x, y) => y - x);
      return (a + 0.05) / (b + 0.05) < 4.5;
    })
    .map((e) => e.textContent.slice(0, 40));
  const menu = [...document.querySelectorAll("#labs-tools a")].filter(seen).map((e) => {
    const r = e.getBoundingClientRect();
    return { height: r.height, right: r.right };
  });
  return {
    wide: document.documentElement.scrollWidth,
    tall: document.documentElement.scrollHeight,
    images: images.map((i) => i.naturalWidth),
    faint,
    menu,
    bar: document.getElementById("labs-bar").getBoundingClientRect().height,
    title: document.querySelector("h1").getBoundingClientRect().bottom,
  };
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/plugins-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  await mkdir(out, { recursive: true });
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  try {
    const { ws, api } = await connect(browser);
    const loads = [];
    api.on((m) => m.method === "Page.loadEventFired" && loads.shift()?.());
    await api.send("Page.enable");
    const run = async (expression) => {
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    const picture = async (name, width, height) => {
      const clip = { x: 0, y: 0, width, height, scale: 1 };
      const shot = await api.send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
      await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
    };
    for (const scheme of ["light", "dark"]) {
      await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      for (const { width, height } of [PHONE, { width: 1200, height: 900 }]) {
        const at = `${width} ${scheme}`;
        await api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width < 600 });
        const loaded = new Promise((ok) => loads.push(ok));
        await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/plugins/` });
        await Promise.race([loaded, sleep(15_000)]);
        const page = await run(`(${look})()`);
        await picture(`plugins-${width}-${scheme}`, width, page.tall);
        assert.ok(page.wide <= width, `${at}: the page scrolls sideways: ${page.wide} px wide`);
        assert.ok(page.images.length >= 4 && page.images.every((w) => w > 0), `${at}: a picture did not load: ${page.images}`);
        assert.deepEqual(page.faint, [], `${at}: text with too little contrast`);
        let menu = page;
        if (width === PHONE.width) {
          assert.equal(page.menu.length, 0, `${at}: the menu is open before the button is pressed`);
          await run("document.getElementById('labs-menu').click()");
          menu = await run(`(${look})()`);
          await picture(`menu-${width}-${scheme}`, width, height);
          assert.ok(menu.title < height, `${at}: the open menu pushes the page's title out of sight (${menu.title} px)`);
          assert.ok(menu.bar <= height / 2, `${at}: the open menu takes more than half of the screen (${menu.bar} px)`);
          assert.ok(menu.menu.every((a) => a.height >= 24), `${at}: a link of the menu is under 24 px`);
          assert.deepEqual(menu.faint, [], `${at}: menu text with too little contrast`);
        }
        assert.ok(menu.menu.length >= 10, `${at}: ${menu.menu.length} links in the menu`);
        assert.ok(menu.wide <= width && menu.menu.every((a) => a.right <= width), `${at}: the menu is wider than the screen`);
        console.log(`plugins: ${at} ok (page ${page.tall} px, bar ${menu.bar} px, title at ${menu.title} px)`);
      }
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`plugins: ${e.message}`);
  process.exit(1);
});
