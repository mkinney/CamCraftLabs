// The pictures at the top of the tool pages and the small pictures of the home page in headless Chrome
// (CamCraftLabs#1490), on two phones, a desktop and two low laptop windows (CamCraftLabs#1511), light and
// dark: nothing scrolls sideways, the picture and the whole first control of the tool stand on the first
// screen, the picture is drawn in its colours on the ground of its card, and the small pictures of the
// home page can be read. CI runs it after the site build and uploads the pictures.
// Original code over headless Chrome's DevTools protocol; no npm packages: Node 22+.
//
// Usage: node scripts/site/hero-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, resolve, sep } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../crates/machinability-web/web/chrome.mjs";

// The two low windows are the ones where the start control was below the first screen (CamCraftLabs#1511).
const SIZES = [
  { width: 360, height: 740 },
  { width: 390, height: 844 },
  { width: 1440, height: 900 },
  { width: 1366, height: 768 },
  { width: 1366, height: 650 },
];
const LEAST_TYPE = 10.5; // px: the smallest type of a small picture, as the browser draws it
const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml", ".webp": "image/webp" };
// The page and the control that starts it: the first thing a visitor presses to use the tool.
const PAGES = {
  "nclint-web/": "#control",
  "postcheck-web/": "#control",
  "formulas-web/": "#calc",
  "machinability/": "#file",
  "moldability/": "#file",
};

// Runs in the page: what a visitor sees on the first screen, and how the pictures are drawn.
function look(start, width) {
  const box = (e) => {
    const r = e.getBoundingClientRect();
    return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height };
  };
  const wide = document.documentElement.scrollWidth;
  // What reaches past the screen, so that a failure names its cause. A phone makes the window as wide as the page.
  const over = [...document.querySelectorAll("body *")].filter((e) => wide > width && box(e).right > width + 0.5).slice(0, 8)
    .map((e) => `${e.tagName.toLowerCase()}${e.id ? `#${e.id}` : ""} right=${Math.round(box(e).right)}`);
  const hero = document.querySelector(".labs-hero");
  const btn = document.querySelector(start);
  const css = (e, name) => getComputedStyle(e)[name];
  const shown = (e) => e.getClientRects().length > 0;
  const pictures = [...document.querySelectorAll(".labs-hero svg, svg.labs-thumb")];
  return {
    wide, over,
    hero: hero && box(hero),
    start: btn && box(btn),
    card: hero ? css(hero, "backgroundColor") : "",
    line: document.querySelector(".labs-banner")?.innerText.trim() ?? "",
    commit: document.querySelector(".labs-build code")?.textContent ?? "",
    under: [...document.querySelectorAll("main > *, body > section")].map((e) => box(e).bottom)
      .every((b) => b <= (document.querySelector(".labs-build")?.getBoundingClientRect().bottom ?? 0)),
    strip: [...document.querySelectorAll(".labs-hero .labs-strip img")].map((e) => ({ ...box(e), loaded: e.naturalWidth > 0 })),
    drawings: [...document.querySelectorAll(".labs-hero svg")].map(box),
    thumbs: [...document.querySelectorAll(".labs-thumb")].map(box),
    grounds: pictures.flatMap((p) => [...p.querySelectorAll(".mv-bg")].map((e) => [css(e, "fill"), css(p.closest(".labs-hero") ?? p, "backgroundColor")])),
    balls: pictures.flatMap((p) => [...p.querySelectorAll(".labs-hero-ball")].map((e) => [css(e, "fill"), css(e, "stroke")])),
    marks: pictures.flatMap((p) => [...p.querySelectorAll(".labs-hero-dim")].map((e) => css(e, "stroke"))),
    type: [...document.querySelectorAll(".labs-thumb text")].filter(shown)
      .map((e) => ({ text: e.textContent, px: parseFloat(css(e, "fontSize")) * e.getScreenCTM().a, right: box(e).right, edge: box(e.closest("svg")).right })),
  };
}

// The rules for one page, light or dark.
function check(s, { path, width, height, dark }) {
  assert.match(s.line, /can be wrong, so check them\.$/, "the line at the top says to check the results");
  assert.match(s.commit, /^[0-9a-f]{8}$/, "the build commit is short");
  assert.ok(s.under, "the build commit is not at the end of the page");
  assert.ok(s.wide <= width, `it scrolls sideways: ${s.wide} px wide; past the screen: ${s.over.join("; ") || "nothing found"}`);
  for (const [fill, card] of s.grounds) assert.equal(fill, card, "the ground of the part picture is not the card's");
  for (const [fill, stroke] of s.balls) assert.ok(fill === "none" && stroke !== "none", `a ball of the sketch is not an outline: ${fill}, ${stroke}`);
  for (const stroke of s.marks) assert.notEqual(stroke, "none", "the mark of the cusp height is not drawn");
  if (!path) {
    assert.equal(s.thumbs.length, 5, `${s.thumbs.length} small pictures, 5 wanted`);
    for (const b of s.thumbs) assert.ok(b.width >= 120 && b.left >= 0 && b.right <= width, `a small picture is not in view: ${JSON.stringify(b)}`);
    assert.ok(s.type.length >= 5, "the small pictures have no words");
    for (const t of s.type) {
      assert.ok(t.px >= LEAST_TYPE, `"${t.text}" is ${t.px.toFixed(1)} px high, too small to read`);
      assert.ok(t.right <= t.edge, `"${t.text}" runs out of its picture`);
    }
    return;
  }
  assert.ok(s.hero, "no picture at the top");
  assert.ok(s.hero.width > 0 && s.hero.left >= 0 && s.hero.right <= width, `the picture is not in view: ${JSON.stringify(s.hero)}`);
  for (const d of s.drawings) assert.ok(d.height >= 80 && d.width >= 120, `the drawing is too small to see: ${JSON.stringify(d)}`);
  assert.equal(s.strip.length, path === "machinability/" ? 3 : 0, "the strip has three pictures");
  for (const p of s.strip) assert.ok(p.loaded && p.width >= 90 && p.top === s.strip[0].top, `a picture of the strip: ${JSON.stringify(p)}`);
  assert.ok(s.start, "no start control");
  assert.ok(s.hero.bottom <= s.start.top, "the picture stands above the start control");
  assert.ok(s.start.height > 0 && s.start.bottom <= height, `the start control needs a scroll: ${JSON.stringify(s.start)}`);
  const [r, g, b] = s.card.match(/[\d.]+/g).map(Number);
  assert.equal(0.299 * r + 0.587 * g + 0.114 * b < 128, dark, `the card does not follow the palette: ${s.card}`);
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

async function main(argv) {
  const [dir, out] = argv.filter((a, i) => !a.startsWith("--") && argv[i - 1] !== "--chrome");
  assert.ok(dir && out, "usage: node scripts/site/hero-phone-test.mjs <site-dir> <picture-dir> [--chrome <path>]");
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
    const open = async (path) => {
      const loaded = new Promise((ok) => loads.push(ok));
      await api.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${path}` });
      await Promise.race([loaded, sleep(15_000)]);
    };
    const run = async (f, ...args) => {
      const expression = `(${f})(${args.map((a) => JSON.stringify(a)).join(", ")})`;
      const { result, exceptionDetails } = await api.send("Runtime.evaluate", {
        expression, returnByValue: true, awaitPromise: true,
      });
      assert.ok(!exceptionDetails, exceptionDetails?.exception?.description);
      return result.value;
    };
    for (const { width, height } of SIZES) {
      await api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: width < 600 });
      for (const scheme of ["light", "dark"]) {
        await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
        for (const [path, start] of [...Object.entries(PAGES), ["", "a.tool"]]) {
          const name = `${path.replace(/\/$/, "") || "home"}-${width}x${height}-${scheme}`;
          try {
            await open(path);
            const seen = await run(look, start, width);
            const shot = await api.send("Page.captureScreenshot", { format: "png" });
            await writeFile(join(out, `${name}.png`), Buffer.from(shot.data, "base64"));
            check(seen, { path, width, height, dark: scheme === "dark" });
          } catch (e) {
            failed.push(`${name}: ${e.message}`);
          }
        }
      }
    }
    ws.close();
  } finally {
    await close(browser);
    server.close();
  }
  if (failed.length) {
    for (const f of failed) console.error(`hero-phone: ${f}`);
    throw new Error(`${failed.length} failure(s)`);
  }
  console.log(`hero-phone: ok, pictures in ${out}`);
}

await main(process.argv.slice(2));
