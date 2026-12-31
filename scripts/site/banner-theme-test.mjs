// The line at the top (sitelib.LINES) in headless Chrome on the two pages with a theme switch of their own, machinability and
// moldability (CamCraftLabs#1513), at phone width: it is light or dark as the page is, with the system setting and with
// each choice of the page's Auto / Light / Dark switch, and its text keeps 4.5:1 (WCAG AA).
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/banner-theme-test.mjs <site-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";
import { startServer } from "../../crates/nclint-web/web/smoke-server.mjs";

const PAGES = ["machinability/", "moldability/"];

// Runs in the page: the theme in force, and the colours of the page and of the banner.
function look() {
  const parse = (s) => /rgba?\(([^)]+)\)/.exec(s)[1].split(/[\s,/]+/).filter(Boolean).map(Number);
  const lum = (s) => {
    const [r, g, b] = parse(s).slice(0, 3).map((c) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const banner = document.querySelector(".labs-banner");
  const style = getComputedStyle(banner);
  const [low, high] = [lum(style.color), lum(style.backgroundColor)].sort((a, b) => a - b);
  return {
    seen: banner.getClientRects().length > 0,
    pressed: [...document.querySelectorAll('#theme button[aria-pressed="true"]')].map((b) => b.value),
    page: lum(getComputedStyle(document.body).backgroundColor) < 0.2 ? "dark" : "light",
    banner: lum(style.backgroundColor) < 0.2 ? "dark" : "light",
    contrast: (high + 0.05) / (low + 0.05),
  };
}

async function main(argv) {
  const dir = argv.find((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir, "usage: node scripts/site/banner-theme-test.mjs <site-dir> [--chrome <path>]");
  const chrome = findChrome(argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH);
  const { server, url: root } = await startServer(resolve(dir));
  const watchdog = setTimeout(() => {
    console.error("banner theme: timed out");
    process.exit(1);
  }, 120_000);
  let browser = null;
  try {
    browser = await launch(chrome);
    const { ws, api } = await connect(browser);
    const run = async (expression) => {
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    await api.send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 1, mobile: false });
    for (const path of PAGES) {
      const url = new URL(path, root).href;
      await api.send("Page.navigate", { url });
      const ready = `document.readyState === "complete" && location.href`;
      for (let i = 0; i < 150 && (await run(ready).catch(() => "")) !== url; i += 1) await sleep(100);
      assert.equal(await run(ready), url, `/${path} did not load`);
      for (const system of ["light", "dark"]) {
        await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: system }] });
        for (const choice of ["auto", "light", "dark"]) {
          const at = `/${path}, system ${system}, ${choice} chosen`;
          const want = choice === "auto" ? system : choice;
          await run(`document.querySelector('#theme button[value="${choice}"]').click()`);
          const s = await run(`(${look})()`);
          assert.ok(s.seen, `${at}: no banner is seen`);
          assert.deepEqual(s.pressed, [choice], `${at}: the pressed button`);
          assert.equal(s.page, want, `${at}: the page`);
          assert.equal(s.banner, want, `${at}: the banner`);
          assert.ok(s.contrast >= 4.5, `${at}: the text of the banner has ${s.contrast.toFixed(2)}:1`);
        }
      }
      console.log(`banner theme: /${path}: ok`);
    }
    ws.close();
  } finally {
    clearTimeout(watchdog);
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`banner theme: ${e.message}`);
  process.exitCode = 1;
});
