// A full-page PNG of the built Labs home page, for the review of a pull request that changes it
// (CamCraftLabs#457). CI runs it after the site build and uploads the picture as an artifact.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/screenshot.mjs <site-dir> <out.png> [--chrome <path>]

import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml" };

// Serves `dir` on 127.0.0.1 (a page's CSP allows its own origin only, so file:// is not used).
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

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/screenshot.mjs <site-dir> <out.png> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  const server = await serve(dir);
  const browser = await launch(findChrome(given));
  try {
    const { ws, api } = await connect(browser);
    await api.send("Page.enable");
    await api.send("Emulation.setDeviceMetricsOverride", { width: 1200, height: 900, deviceScaleFactor: 1, mobile: false });
    const loaded = new Promise((ok) => api.on((m) => m.method === "Page.loadEventFired" && ok()));
    await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/` });
    await Promise.race([loaded, sleep(15_000)]);
    const { result } = await api.send("Runtime.evaluate", {
      expression: "[document.querySelector('h1')?.textContent ?? '', getComputedStyle(document.body).maxWidth]",
      returnByValue: true,
    });
    const [title, maxWidth] = result.value;
    assert.match(title, /CamCraft Labs/, "the home page did not load");
    assert.notEqual(maxWidth, "none", "the style sheet did not load");
    const metrics = await api.send("Page.getLayoutMetrics");
    const height = Math.ceil((metrics.cssContentSize ?? metrics.contentSize).height);
    await api.send("Emulation.setDeviceMetricsOverride", { width: 1200, height, deviceScaleFactor: 1, mobile: false });
    const shot = await api.send("Page.captureScreenshot", { format: "png" });
    const png = Buffer.from(shot.data, "base64");
    assert.ok(png.length > 1000, "empty screenshot");
    await writeFile(out, png);
    console.log(`screenshot: ${out} (${png.length} bytes)`);
    // CamCraftLabs#997: no sideways scrolling on a 360 px phone, in the light and the dark palette.
    for (const scheme of ["light", "dark"]) {
      await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      await api.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 740, deviceScaleFactor: 1, mobile: true });
      await sleep(200);
      const { result: wide } = await api.send("Runtime.evaluate", {
        expression: "document.documentElement.scrollWidth",
        returnByValue: true,
      });
      assert.ok(wide.value <= 360, `the home page scrolls sideways at 360 px (${scheme}): ${wide.value} px wide`);
      console.log(`screenshot: 360 px ${scheme}: ${wide.value} px wide, no sideways scrolling`);
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`screenshot: ${e.message}`);
  process.exit(1);
});
