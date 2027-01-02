// The machinability and moldability pages of the built site in each language of their list, in headless Chrome
// (CamCraftLabs#1704): what the site build adds to a page (the top bar, the line at the top, the example with its
// picture, the build commit) is in the chosen language too. In every language no text lacks its words and nothing
// makes a phone scroll sideways; in Japanese, whose letters are others, no English is left but names; the theme button
// says what it does in the language of the page; English again is the page as it was. smoke-language.mjs has the rest.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/page-language-test.mjs <site-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";
import { startServer } from "../../crates/nclint-web/web/smoke-server.mjs";

const PAGES = ["machinability/", "moldability/"];
const WIDTHS = [1280, 390];
// The parts that the site build adds: each must be there, else this test looks at nothing.
const ADDED = ["#labs-bar", ".labs-banner", ".labs-hero", ".labs-build"];

// Runs in the page: each text and each text of an attribute under `roots`, without what is marked as a name or written
// by a script.
function texts(roots) {
  const out = [];
  const inside = (e) => e.closest(roots);
  const skip = '[translate="no"], [data-code="all"], code, script, style, select';
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) if (inside(walk.currentNode.parentElement) && !walk.currentNode.parentElement.closest(`${skip}, [data-code]`)) out.push(walk.currentNode.data);
  for (const e of document.body.querySelectorAll("*")) {
    if (inside(e) && !e.closest(skip)) for (const name of ["title", "aria-label", "alt", "placeholder"]) out.push(e.getAttribute(name) ?? "");
  }
  return out.map((x) => x.replace(/\s+/g, " ").trim()).filter(Boolean);
}

async function main(argv) {
  const dir = argv.find((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir, "usage: node scripts/site/page-language-test.mjs <site-dir> [--chrome <path>]");
  const chrome = findChrome(argv.includes("--chrome") ? argv[argv.indexOf("--chrome") + 1] : process.env.CHROME_PATH);
  const { server, url: root } = await startServer(resolve(dir));
  const watchdog = setTimeout(() => {
    console.error("page language: timed out");
    process.exit(1);
  }, 180_000);
  let browser = null;
  try {
    browser = await launch(chrome);
    const { ws, api } = await connect(browser);
    const run = async (expression) => {
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    const until = async (expression, what) => {
      for (let i = 0; i < 600; i += 1, await sleep(50)) if (await run(expression).catch(() => false)) return;
      assert.fail(`${what}: not in 30 s`);
    };
    const faults = [];
    for (const path of PAGES) {
      await api.send("Page.navigate", { url: new URL(`${path}?lang=en`, root).href });
      await until(`location.pathname === "/${path}" && document.readyState === "complete" && !document.getElementById("link-open")?.disabled`, `/${path}`);
      for (const part of ADDED) assert.ok(await run(`!!document.querySelector(${JSON.stringify(part)})`), `/${path}: no ${part}`);
      const choose = async (tag) => {
        await run(`(() => { const l = document.getElementById("language"); l.value = ${JSON.stringify(tag)}; l.dispatchEvent(new Event("change")); })()`);
        const lang = await run(`[...document.getElementById("language").options].find((o) => o.value === ${JSON.stringify(tag)}).lang`);
        await until(`document.documentElement.lang === ${JSON.stringify(lang)}`, `/${path} in ${tag}`);
      };
      const button = () => run(`document.getElementById("labs-theme").getAttribute("aria-label")`);
      const press = (theme) => run(`document.querySelector('#theme button[value="${theme}"]').click()`);
      await press("light");
      // In the added parts every text is a word of the page; in the page itself a product or a file keeps its name, so
      // there only three words in a row count.
      const seen = async () => [await run(`(${texts})(${JSON.stringify(ADDED.join(", "))})`), await run(`(${texts})("main")`)];
      const english = await seen();
      const known = new Set([...english[0].filter((x) => /[a-z]{2}/i.test(x)), ...english[1].filter((x) => /([a-z]{2,} ){2}[a-z]{2}/.test(x))]);
      const tags = await run(`[...document.getElementById("language").options].map((o) => o.value).filter((v) => v !== "en")`);
      assert.ok(tags.includes("ja"), tags.join(" "));
      for (const tag of tags) {
        await choose(tag);
        const missing = await run(`document.documentElement.dataset.untranslated`);
        if (missing) faults.push(`/${path} in ${tag}: no entry for ${JSON.stringify(missing.split("\n"))}`);
        for (const width of WIDTHS) {
          await api.send("Emulation.setDeviceMetricsOverride", { width, height: 844, deviceScaleFactor: 1, mobile: false });
          const wide = await run(`document.documentElement.scrollWidth`);
          if (wide > width) faults.push(`/${path} in ${tag}: ${wide} px wide in a window of ${width} px`);
        }
      }
      await choose("ja");
      const left = [...new Set((await seen()).flat())].filter((x) => known.has(x));
      if (left.length) faults.push(`/${path} in ja: in English still: ${JSON.stringify(left)}`);
      const dark = await button();
      await press("dark");
      const light = await button();
      await choose("de");
      const german = await button();
      if (new Set([dark, light, german, "Switch to dark theme", "Switch to light theme"]).size !== 5) faults.push(`/${path}: the theme button says ${JSON.stringify([dark, light, german])}`);
      await choose("en");
      assert.equal(await button(), "Switch to light theme", `/${path}: the theme button in English again`);
      await press("light");
      assert.deepEqual(await seen(), english, `/${path}: English again`);
      console.log(`page language: /${path}: ${tags.length} languages looked at`);
    }
    ws.close();
    assert.equal(faults.length, 0, `${faults.length} faults\n${faults.join("\n")}`);
  } finally {
    clearTimeout(watchdog);
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

main(process.argv.slice(2)).catch((e) => {
  console.error(`page language: ${e.message}`);
  process.exitCode = 1;
});
