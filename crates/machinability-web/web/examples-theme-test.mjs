// Headless-Chrome test of the machinability example report pages on the built Labs site
// (CamCraftLabs#427). Original code. The pages come from `machinability render <part> --page` (a static page with
// no script of its own) with the shared top bar added by the site build. Checks that the bar's
// light/dark button switches the page and the colours inside its pictures (through the `data-theme`
// attribute the bar sets), that the page follows the system setting while no choice is saved, and
// that the choice holds on the next page. The same checks on the page alone are in theme-test.mjs
// (--static) and in crates/machinability/tests/theme.rs.
// Usage: node examples-theme-test.mjs <site-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";

// Page-side helpers: colour parsing and relative luminance (as in theme-test.mjs).
const LIB = `
  const parse = (s) => {
    const m = /rgba?\\(([^)]+)\\)/.exec(s ?? "");
    if (!m) return null;
    const p = m[1].split(/[\\s,/]+/).filter(Boolean).map(Number);
    return [p[0], p[1], p[2]];
  };
  const lum = ([r, g, b]) => {
    const f = (c) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
  };
`;

const STATE = `(() => {${LIB}
  const r = document.documentElement;
  const fill = (sel) => {
    const e = document.querySelector(sel);
    return e ? lum(parse(getComputedStyle(e).fill)) < 0.2 : null;
  };
  const bar = document.getElementById("labs-theme");
  return {
    attr: r.dataset.theme ?? null,
    labsPage: r.hasAttribute("data-labs-page"),
    bar: !!document.getElementById("labs-bar"),
    stored: localStorage.getItem("machinability-theme"),
    dark: lum(parse(getComputedStyle(document.body).backgroundColor)) < 0.2,
    picDark: fill("svg .mv-bg"),
    cpDark: fill(".cp svg rect"),
    scripts: [...document.scripts].map((s) => s.src),
    label: bar?.getAttribute("aria-label") ?? null,
  };
})()`;

function args(argv) {
  const out = { dir: null, chrome: process.env.CHROME_PATH ?? null };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--chrome") out.chrome = argv[++i];
    // As every other caller: the smoke server answers a relative folder with 403 (its path check
    // compares an absolute file with it), so the folder is made absolute here.
    else out.dir = resolve(argv[i]);
  }
  assert.ok(out.dir, "usage: node examples-theme-test.mjs <site-dir> [--chrome <path>]");
  return out;
}

async function main() {
  const a = args(process.argv.slice(2));
  const chrome = findChrome(a.chrome);
  const { server, url: root } = await startServer(a.dir);
  let browser = null;
  let ws = null;
  const errors = [];
  const watchdog = setTimeout(() => {
    console.error("examples theme test timed out");
    process.exit(1);
  }, 120_000);
  try {
    browser = await launch(chrome);
    const conn = await connect(browser);
    ws = conn.ws;
    const api = conn.api;
    api.on((m) => {
      if (m.method === "Runtime.exceptionThrown") errors.push(`uncaught: ${m.params.exceptionDetails.exception?.description}`);
      if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error")
        errors.push(`console.error: ${m.params.args.map((x) => x.value ?? x.description).join(" ")}`);
      if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(`${m.params.entry.source}: ${m.params.entry.text}`);
    });
    await api.send("Runtime.enable");
    await api.send("Log.enable");
    const evaluate = async (expression) => {
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (r.exceptionDetails) throw new Error(`in page: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`);
      return r.result?.value ?? null;
    };
    const system = (scheme) => api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    // Page.navigate can return before the new document is in place, and the old about:blank is
    // already "complete": wait for the new document itself (location.href), as theme-test.mjs does.
    const navigate = async (url) => {
      await api.send("Page.navigate", { url });
      for (let i = 0; i < 100; i += 1) {
        const settled = await evaluate(`document.readyState === "complete" && location.href`).catch(() => false);
        if (settled === url) return;
        await sleep(100);
      }
      throw new Error(`the page did not settle: ${url}`);
    };
    const state = () => evaluate(STATE);
    // The colours of a page follow an emulated system setting at once (CSS), but the bar's label is
    // set by the page's script on the matchMedia change event: it follows a moment later.
    const settled = async (check, what) => {
      let last = null;
      for (let i = 0; i < 50; i += 1) {
        last = await state();
        if (check(last)) return last;
        await sleep(100);
      }
      assert.fail(`${what}: the page did not settle: ${JSON.stringify(last)}`);
    };
    const press = () => evaluate(`document.getElementById("labs-theme").click()`);

    const part = new URL("machinability/examples/undercut.html", root).href;
    const index = new URL("machinability/examples/", root).href;

    // The page itself: the bar, the shared palette hook, and only the shared script.
    await system("light");
    await navigate(part);
    let s = await state();
    assert.ok(s.bar, "the example page has the shared top bar");
    assert.ok(s.labsPage, "the example page carries data-labs-page");
    assert.equal(s.scripts.length, 1, "the page adds no script of its own");
    assert.match(s.scripts[0], /\/labs-bar\.js\?v=[0-9a-f]{12}$/);
    // No choice saved yet: the page follows the system setting, pictures included.
    assert.equal(s.attr, null, "no theme chosen yet");
    assert.deepEqual([s.dark, s.picDark, s.cpDark], [false, false, false], "the system light theme");
    assert.equal(s.label, "Switch to dark theme", "the bar offers dark");
    // The system setting changes while the page is open.
    await system("dark");
    s = await settled((x) => x.label === "Switch to light theme", "the bar notices the dark system");
    assert.deepEqual([s.dark, s.picDark, s.cpDark], [true, true, true], "the system dark theme");
    assert.equal(s.label, "Switch to light theme", "the bar offers light");
    // The bar's button switches the page and the colours inside the pictures (CamCraftLabs#427).
    await press();
    s = await state();
    assert.equal(s.attr, "light", "the button chose light over the dark system setting");
    assert.equal(s.stored, "light", "the choice is saved under the key of #270");
    assert.deepEqual([s.dark, s.picDark, s.cpDark], [false, false, false], "the pictures follow the button");
    assert.equal(s.label, "Switch to dark theme", "the bar label follows");
    // The choice holds against the system setting and on the next page.
    await system("light");
    s = await state();
    assert.deepEqual([s.dark, s.picDark, s.cpDark], [false, false, false], "the choice holds on a light system");
    await press();
    s = await state();
    assert.equal(s.attr, "dark", "the button chose dark");
    assert.deepEqual([s.dark, s.picDark, s.cpDark], [true, true, true], "dark again, pictures included");
    await navigate(index);
    s = await state();
    assert.equal(s.stored, "dark", "the examples index reads the saved choice");
    assert.ok(s.dark, "the examples index keeps the Dark choice");
    // The examples index is a site page of its own; back to the part page for a clean console.
    await navigate(part);
    assert.deepEqual(errors, [], `the console must stay clean:\n  ${errors.join("\n  ")}`);
    console.log("examples theme test passed: the bar's button switches the example page and its pictures, the choice holds");
  } finally {
    clearTimeout(watchdog);
    ws?.close();
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

main().catch((e) => {
  console.error(`examples theme test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
