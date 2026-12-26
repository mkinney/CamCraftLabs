// The start pages of the translated docs in headless Chrome (CamCraftLabs#1336), a part of docs-phone-test.mjs: the home
// page, /docs/ and /docs/guide/ at phone and wide size, and the old addresses of the CamCraft pilot.
// Original code. Contrast ratio and relative luminance as WCAG 2.2 defines them (1.4.3: 4.5:1, 1.4.6: 7:1; 2.5.5: 44 px, 2.5.8: 24 px).

import assert from "node:assert/strict";
import { sleep } from "../../crates/machinability-web/web/chrome.mjs";

const tap = (width) => (width <= 360 ? 44 : 24); // CSS px, on a phone and with a mouse
const contrast = (path) => (path ? 7 : 4.5); // the docs pages; the home page has the link colour of the whole site
const PAGES = { "": "home", "docs/": "docs", "docs/guide/": "docs-guide" };
const LINKS = ".docs-pick a, .docs-pages a, .docs-big a, .docs-guide h2 a, .docs-project :is(h2, h3) a, a.tool";
// languages of the browser -> the languages that the guide offers first
const READERS = [
  [["sv-SE", "de"], ["sv", "de"]],
  [["he-IL", "en-US"], ["he"]],
  [["pt-AO"], ["pt-PT"]],
  [["en-US", "en"], []],
];
// old address of the pilot -> where it goes on to
const MOVED = {
  "docs/camcraft/de/work-origin/": "docs/guide/de/user-guide/work-origin/",
  "docs/camcraft/zh-CN/": "docs/guide/zh-CN/",
  "docs/camcraft/": "docs/guide/",
};

// Runs in the page.
function look(links) {
  const rgb = (c) => c.match(/[\d.]+/g).map(Number);
  const light = (c) => {
    const [r, g, b] = c.slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const behind = (e) => {
    for (let at = e; at; at = at.parentElement) {
      const c = rgb(getComputedStyle(at).backgroundColor);
      if (c.length === 3 || c[3] === 1) return c;
    }
    return [255, 255, 255];
  };
  const list = document.querySelector(".docs-pick, .docs-pages");
  const above = [...document.querySelectorAll(".docs-wip p[lang]")].filter(
    (p) => list && p.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING);
  return {
    path: location.pathname,
    wide: document.documentElement.scrollWidth,
    links: [...document.querySelectorAll(links)].map((e) => {
      const r = e.getBoundingClientRect();
      const [hi, lo] = [light(rgb(getComputedStyle(e).color)), light(behind(e))].sort((a, b) => b - a);
      return { text: e.textContent, left: r.left, right: r.right, width: r.width, height: r.height, contrast: (hi + 0.05) / (lo + 0.05) };
    }),
    langs: [...document.querySelectorAll(".docs-pick a")].map((a) => a.hreflang),
    end: document.querySelector(".docs-pick a")?.getBoundingClientRect().bottom,
    docs: Math.max(0, (document.querySelector('a.tool[href="docs/guide/"]')?.getBoundingClientRect().top ?? 0) + scrollY - 80),
    marked: document.querySelectorAll(".docs-pick .docs-yours").length,
    above: above.map((p) => p.lang),
    below: [...document.querySelectorAll("#docs-others p[lang]")].map((p) => p.lang),
    stored: localStorage.length + sessionStorage.length + document.cookie.length,
  };
}

// Runs in the page: each movement since the page began to load, with what moved, from where to where, and when.
function shifts() {
  const name = (n) => (n?.nodeType === 1 ? n.tagName.toLowerCase() + (n.id && `#${n.id}`) + [...n.classList].map((c) => `.${c}`).join("") : n?.nodeName ?? "?");
  const at = (r) => `${Math.round(r.x)},${Math.round(r.y)} ${Math.round(r.width)}x${Math.round(r.height)}`;
  const rows = [];
  return new Promise((ok) => {
    new PerformanceObserver((l) => l.getEntries().forEach((e) => rows.push({
      value: e.value,
      ms: Math.round(e.startTime),
      moved: e.sources.map((s) => `${name(s.node)} from ${at(s.previousRect)} to ${at(s.currentRect)}`),
    }))).observe({ type: "layout-shift", buffered: true });
    const [nav] = performance.getEntriesByType("navigation");
    const drawn = performance.getEntriesByType("paint").map((p) => `${p.name} ${Math.round(p.startTime)}`).join(", ");
    setTimeout(() => ok({ rows, load: Math.round(nav.loadEventEnd), sorted: Math.round(nav.domContentLoadedEventEnd), drawn }), 200);
  });
}

const told = ({ rows, load }) =>
  rows.map((r) => `${r.value.toFixed(3)} at ${r.ms} ms (loaded at ${load} ms): ${r.moved.join("; ") || "no element named"}`).join("\n  ");

function judge(what, seen, width) {
  const [size, ratio] = [tap(width), contrast(seen.path.slice(1))];
  assert.ok(seen.wide <= width, `${what}: it scrolls sideways at ${width} px: ${seen.wide} px wide`);
  assert.ok(seen.links.length >= 3, `${what}: ${seen.links.length} large links`);
  for (const l of seen.links) {
    assert.ok(l.width >= size && l.height >= size, `${what}: a link under ${size} px: ${JSON.stringify(l)}`);
    assert.ok(l.left >= 0 && l.right <= width, `${what}: a link is not in view: ${JSON.stringify(l)}`);
    assert.ok(l.contrast >= ratio, `${what}: a link with a contrast under ${ratio}: ${JSON.stringify(l)}`);
  }
}

// `open(path)` loads a page, `run(fn, ...args)` runs a function in it, `picture(name, width, height, y)` writes a file,
// `how` says how the server answers (docs-phone-test.mjs).
export async function startPages({ api, open, run, picture, size, scripts, how }) {
  const failed = [];
  const attempt = async (what, f) => {
    try {
      await f();
      console.log(`docs-start: ${what} ok`);
    } catch (e) {
      failed.push(e.message);
    }
  };
  const scheme = (value) => api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value }] });
  const plain = {};
  await scripts(false);
  for (const [width, height, tone] of [[360, 740, "light"], [360, 740, "dark"], [1200, 900, "light"], [1200, 900, "dark"]]) {
    await size(width, height);
    await scheme(tone);
    for (const [path, name] of Object.entries(PAGES)) {
      await attempt(`/${path} ${width} px ${tone}`, async () => {
        await open(path);
        const seen = await run(look, LINKS);
        await picture(`${name}-${width}-${tone}`, width, path ? height : 480, path ? 0 : seen.docs); // home: its docs part
        judge(`/${path} ${width} px ${tone}`, seen, width);
        if (!path) return;
        plain[path] = seen;
        assert.deepEqual(seen.above, ["en"], `/${path}: warnings before the languages`);
        assert.ok(seen.below.length >= seen.langs.length, `/${path}: ${seen.below.length} warnings below the languages`);
      });
    }
  }
  await scheme("light");
  await attempt("the old addresses go on", async () => {
    for (const [from, to] of Object.entries(MOVED)) {
      await open(from);
      let at = "";
      for (let i = 0; i < 50 && at !== `/${to}`; i += 1) {
        await sleep(100);
        // The page can change while it is asked, and its load event must be over before the next page opens.
        at = await run(() => (document.readyState === "complete" ? location.pathname : "")).catch(() => "");
      }
      await sleep(200);
      assert.equal(at, `/${to}`, `/${from} goes on to another page`);
    }
  });
  await scripts(true);
  await size(360, 740);
  const { userAgent } = await api.send("Browser.getVersion");
  for (const [wanted, first] of READERS) {
    await api.send("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: wanted.join(",") });
    for (const path of ["docs/", "docs/guide/"]) {
      await attempt(`/${path} for a browser in ${wanted.join(", ")}`, async () => {
        await open(path);
        const seen = await run(look, LINKS);
        const what = `/${path} for ${wanted.join(", ")}`;
        const moves = await run(shifts); // before the picture, which is no part of the load
        await picture(`${path.replaceAll("/", "-")}browser-${wanted[0]}`, 360, 740);
        judge(what, seen, 360);
        const rest = plain[path].langs.filter((l) => !first.includes(l));
        assert.deepEqual(seen.langs, [...first, ...rest], `${what}: the order of the languages`);
        if (path === "docs/guide/") assert.ok(seen.end <= 740, `${what}: no language on the first screen of a phone`);
        assert.equal(seen.marked, first.length, `${what}: languages marked`);
        assert.deepEqual(seen.above, [...first.slice(0, 1), "en"], `${what}: the warnings before the languages`);
        assert.equal(seen.below.includes(first[0]), false, `${what}: a warning twice`);
        assert.equal(seen.path, `/${path}`, `${what}: it opened another page`);
        assert.equal(seen.stored, 0, `${what}: it stored something`);
        assert.equal(moves.rows.length, 0, `${what}: the page moves while it loads:\n  ${told(moves)}`);
      });
    }
  }
  // The same pages in two parts: Chrome draws the first part before the script sorts the languages (CamCraftLabs#1354).
  const inParts = async (path, wanted, style) => {
    await api.send("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: wanted.join(",") });
    Object.assign(how, { parts: true, style });
    try {
      await open(path);
      return await run(shifts);
    } finally {
      Object.assign(how, { parts: false, style: null });
    }
  };
  for (const [wanted, first] of READERS) {
    for (const path of ["docs/", "docs/guide/"]) {
      const what = `/${path} in two parts for ${wanted.join(", ")}`;
      await attempt(what, async () => {
        const moves = await inParts(path, wanted, null);
        assert.equal(moves.rows.length, 0, `${what}: the page moves while it loads:\n  ${told(moves)}`);
      });
      if (!first.length) continue;
      // A control, only told: with the old rule, text that is invisible but has a place, the same load moves.
      await attempt(`${what}, the control`, async () => {
        const old = await inParts(path, wanted, (css) => css.replace(".docs-wait .docs{display:none}", ".docs-wait .docs{visibility:hidden}"));
        console.log(`docs-start: control, ${what}, text only invisible: ${told(old) || "no movement"} [${old.drawn}, sorted ${old.sorted} ms]`);
      });
    }
  }
  // TEMPORARY, for CamCraftLabs#1354: how often does a load move, without and with a picture before the reading?
  const OLD = (css) => css.replace(".docs-wait .docs{display:none}", ".docs-wait .docs{visibility:hidden}");
  await api.send("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: "he-IL,en-US" });
  for (const path of ["docs/guide/", "docs/"]) {
    for (const [arm, style, shot] of [["old rule, no picture", OLD, false], ["old rule, picture", OLD, true], ["new rule, picture", null, true]]) {
      how.style = style;
      let moved = 0;
      const examples = new Set();
      for (let i = 0; i < 30; i += 1) {
        await open(path);
        await run(look, LINKS);
        if (shot) await picture("probe", 360, 740);
        const seen = await run(shifts);
        if (seen.rows.length) {
          moved += 1;
          if (examples.size < 3) examples.add(`${told(seen)} [${seen.drawn}, sorted ${seen.sorted} ms]`);
        }
      }
      how.style = null;
      console.log(`docs-start: probe /${path} ${arm}: ${moved} of 30 loads moved`);
      for (const e of examples) console.log(`docs-start: probe example: ${e.replaceAll("\n", " | ")}`);
    }
  }
  return failed;
}
