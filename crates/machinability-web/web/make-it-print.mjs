// The Make it pages (CamCraftLabs#1295) must fit one printed side of Letter and of A4: prints each
// page of a folder to PDF in headless Chrome, counts its sheets, and checks that no text is wider
// than the page, on paper and on a phone. It keeps the PDFs and a picture of each page on the
// screen, with one why open, for the review.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node crates/machinability-web/web/make-it-print.mjs <folder of .html> <out> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readdir, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";

// In inches, as DevTools wants them.
const PAPER = { letter: [8.5, 11], a4: [8.27, 11.69] };

// The sheets of a PDF that Chrome wrote: its page objects are not compressed.
export function sheets(pdf) {
  return (pdf.toString("latin1").match(/\/Type\s*\/Page\b(?!s)/g) ?? []).length;
}

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node make-it-print.mjs <folder of .html> <out> [--chrome <path>]");
  const given = argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH;
  const pages = (await readdir(dir)).filter((f) => f.endsWith(".html")).sort();
  assert.ok(pages.length > 0, `no page in ${dir}`);
  await mkdir(out, { recursive: true });
  const browser = await launch(findChrome(given));
  const bad = [];
  try {
    const { ws, api } = await connect(browser);
    await api.send("Page.enable");
    const value = async (expression) =>
      (await api.send("Runtime.evaluate", { expression, returnByValue: true })).result.value;
    const size = (width, height, mobile) =>
      api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
    for (const page of pages) {
      const name = basename(page, ".html");
      await size(1100, 900, false);
      const loaded = new Promise((ok) => api.on((m) => m.method === "Page.loadEventFired" && ok()));
      await api.send("Page.navigate", { url: pathToFileURL(resolve(dir, page)).href });
      await Promise.race([loaded, sleep(15_000)]);
      assert.match(await value("document.querySelector('h1')?.textContent ?? ''"), /Make it/, `${name} did not load`);
      for (const [paper, [paperWidth, paperHeight]] of Object.entries(PAPER)) {
        const margin = 9 / 25.4;
        const { data } = await api.send("Page.printToPDF", {
          paperWidth, paperHeight, printBackground: false,
          marginTop: margin, marginBottom: margin, marginLeft: margin, marginRight: margin,
        });
        const pdf = Buffer.from(data, "base64");
        await writeFile(join(out, `${name}-${paper}.pdf`), pdf);
        const n = sheets(pdf);
        console.log(`make-it-print: ${name} on ${paper}: ${n} side(s)`);
        if (n !== 1) bad.push(`${name} needs ${n} sides of ${paper}`);
      }
      await value("document.querySelectorAll('section.setup details')[1]?.setAttribute('open', '')");
      const metrics = await api.send("Page.getLayoutMetrics");
      await size(1100, Math.ceil((metrics.cssContentSize ?? metrics.contentSize).height), false);
      const shot = await api.send("Page.captureScreenshot", { format: "png" });
      await writeFile(join(out, `${name}-screen.png`), Buffer.from(shot.data, "base64"));
      await size(360, 740, true);
      await sleep(100);
      const wide = await value("document.documentElement.scrollWidth");
      if (wide > 360) bad.push(`${name} scrolls sideways at 360 px: ${wide} px wide`);
    }
    ws.close();
  } finally {
    await close(browser);
  }
  assert.deepEqual(bad, [], bad.join("; "));
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`make-it-print: ${e.message}`);
  process.exit(1);
});
