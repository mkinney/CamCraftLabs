// Headless-browser test of the languages of a tool page (CamCraftLabs#1676): each language of the list
// writes the whole page with no text missing, the part and its settings stay, the findings are the same, and
// at 360 px no text runs out of its button; the address, the kept choice and the browser's language; English
// loads no catalog, another language one; what the person made or typed stays (smoke-kept.mjs), and a wrong setting is refused (smoke-wrong.mjs). `--shots <folder>`
// also saves pictures of the page, for a person to look at. Original code on the DevTools protocol (chrome.mjs); no npm packages: Node 22+.
// <site-dir> holds the folder <page>/ of the built page: machinability or moldability.
// Usage: node crates/machinability-web/web/smoke-language.mjs <site-dir> <page> [--shots <folder>] [--chrome <path>]

import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";
import { checkKept } from "./smoke-kept.mjs";
import { checkWrong } from "./smoke-wrong.mjs";

// The setting that each page keeps over the languages, another value of its address, and the languages of the
// pictures: a long one, one without spaces, one from right to left where the page has it, and one more.
const PAGES = {
  machinability: { field: "radius", value: "2.5", address: "", shots: ["en", "de", "ja", "ar", "fi"] },
  moldability: { field: "texture", value: "0.05", address: "press=buster-beagle-mk3", shots: ["en", "de", "ja", "hi", "ru"] },
};
const WIDTHS = [360, 1280];

// What the page shows. Run in the page.
const SHOWN = `({
  lang: document.documentElement.lang, dir: document.documentElement.dir, tag: document.getElementById("language").value,
  missing: document.documentElement.dataset.untranslated ?? "", note: !document.getElementById("language-note").hidden,
  search: location.search, same: window.stays === true, status: document.getElementById("status").textContent,
  rules: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent + " " + li.dataset.places),
  lead: document.querySelector("p.lead").textContent,
  catalogs: performance.getEntriesByType("resource").map((e) => e.name.split("/").pop().split("?")[0]).filter((n) => /^page-.*\\.json$/.test(n)),
})`;

// What runs out of its button or over the edge of the page, with every closed part open.
const OVER = `(() => {
  for (const d of document.querySelectorAll("details")) d.open = true;
  const wide = document.documentElement.clientWidth + 1;
  const out = [];
  if (document.documentElement.scrollWidth > wide) out.push("the page is " + document.documentElement.scrollWidth + " px wide");
  for (const e of document.querySelectorAll("main button, main summary, main label, main th, main td, main a, main p, main li, main h2, main h3")) {
    // The head row of the press table is one pixel for a screen reader on a phone; each card has its labels.
    if (!e.checkVisibility() || e.closest("thead")?.offsetWidth === 1) continue;
    const box = e.getBoundingClientRect();
    const cut = e.matches("button, summary, td, th") && e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0;
    if (box.width && (box.right > wide || box.left < -1 || cut)) out.push(e.localName + ": " + e.textContent.trim().slice(0, 60));
  }
  return out;
})()`;

const TABLES = `[...document.querySelectorAll("main table")].filter((t) => t.checkVisibility() && t.offsetWidth > t.parentElement.clientWidth + 1)
  .map((t) => "a table of " + t.offsetWidth + " px in " + t.parentElement.clientWidth + " px: " + (t.id || t.className))`;

// Sentences that are in English still: the same text in both languages, of four words or more. What stays
// English by its mark (a name, a source, a list that the checker's data fills) is left out.
const SENTENCES = `(() => {
  const out = [];
  const walk = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const e = walk.currentNode.parentElement;
    if (e.closest('[translate="no"], [lang="en"], [data-code="all"], code, select, script, svg, #machine-info, .sources')) continue;
    const text = walk.currentNode.data.replace(/\\s+/g, " ").trim();
    if (/(?:[a-z]{2,}[ ,]+){3}[a-z]{2,}/i.test(text)) out.push(text);
  }
  return out;
})()`;

function args(argv) {
  const out = { rest: [], shots: null, chrome: process.env.CHROME_PATH ?? null };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--shots") out.shots = resolve(argv[++i]);
    else if (argv[i] === "--chrome") out.chrome = argv[++i];
    else out.rest.push(argv[i]);
  }
  assert.ok(out.rest.length === 2 && out.rest[1] in PAGES, "usage: node smoke-language.mjs <site-dir> machinability|moldability [--shots <folder>] [--chrome <path>]");
  return { dir: resolve(out.rest[0]), page: out.rest[1], ...out };
}

async function main() {
  const a = args(process.argv.slice(2));
  const { field, value, address, shots } = PAGES[a.page];
  const { server, url: root } = await startServer(a.dir);
  const url = new URL(`${a.page}/`, root).href;
  const errors = [];
  let browser = null;
  let ws = null;
  const watchdog = setTimeout(() => (console.error("the language test timed out"), process.exit(1)), 600_000);
  try {
    browser = await launch(findChrome(a.chrome));
    const conn = await connect(browser);
    ws = conn.ws;
    const { api } = conn;
    api.on((m) => {
      if (m.method === "Runtime.exceptionThrown") errors.push(`uncaught: ${m.params.exceptionDetails.exception?.description}`);
      if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") errors.push(`console.error: ${m.params.args.map((x) => x.value ?? x.description).join(" ")}`);
      if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(`${m.params.entry.source}: ${m.params.entry.text}`);
    });
    for (const domain of ["Runtime", "Log", "Page"]) await api.send(`${domain}.enable`);
    const evaluate = async (expression) => {
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }).catch(() => null);
      return r?.result?.value ?? null;
    };
    const until = async (expression, what, ms = 60_000) => {
      for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(50)) if (await evaluate(expression)) return;
      throw new Error(`${what}: nothing in ${ms / 1000} s (${JSON.stringify(await evaluate(SHOWN))})`);
    };
    const size = (width) => api.send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
    // The browser of a person who reads `languages`, in the order of preference.
    const reader = async (languages) => {
      const { userAgent } = await api.send("Browser.getVersion");
      await api.send("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: languages });
    };
    // Opens the page anew; ready when its checker is loaded, in the language `tag`.
    const open = async (search, tag) => {
      await api.send("Page.navigate", { url: "about:blank" });
      await api.send("Page.navigate", { url: url + search });
      await until(`!document.getElementById("link-open")?.disabled && document.getElementById("language").value === ${JSON.stringify(tag)}`, `the page at "${search}" in ${tag}`);
      return evaluate(SHOWN);
    };
    // Does `act` in the page and waits until the findings are written anew, and until the hint how to rotate
    // the part (rotate.js) stands: it comes later and takes findings off the list. `hint`: false for a part that
    // no way up helps, which gets a plain line.
    const checked = async (act, what, hint = true) => {
      await evaluate(`(() => {
        document.getElementById("findings").append(Object.assign(document.createElement("li"), { id: "before" }));
        ${act}
      })()`);
      await until(`!document.getElementById("before") && !document.getElementById("workspace").hidden`, what);
      if (hint) await until(`document.getElementById("rotate")?.hidden !== false || !!document.querySelector("#rotate strong")`, `${what}: the hint how to rotate it`);
    };
    // The language that the page has already is no change, so it checks nothing.
    const choose = async (tag, hint = true) => (await evaluate(`document.getElementById("language").value`)) === tag || checked(`const l = document.getElementById("language"); l.value = ${JSON.stringify(tag)}; l.dispatchEvent(new Event("change"));`, `the part in ${tag}`, hint);

    // English loads no catalog and shows no line on the translation.
    await reader("en-US,en");
    const plain = await open(address && `?${address}`, "en");
    assert.deepEqual([plain.lang, plain.note, plain.catalogs, plain.missing], ["en", false, [], ""], JSON.stringify(plain));

    // A part and a setting: they stay over every language, with no reload.
    await evaluate(`window.stays = true; document.getElementById(${JSON.stringify(field)}).value = ${JSON.stringify(value)}`);
    await checked(`document.getElementById("example").click();`, "the example part");
    const english = await evaluate(SHOWN);
    assert.ok(english.rules.length > 0, JSON.stringify(english));
    await evaluate(OVER); // opens every closed part
    const sentences = new Set(await evaluate(SENTENCES));

    const tags = await evaluate(`[...document.getElementById("language").options].map((o) => [o.value, o.lang])`);
    assert.ok(tags.length >= 23, tags.join(" "));
    const faults = [];
    await size(360);
    for (const [tag, lang] of tags.slice(1)) {
      await choose(tag);
      const s = await evaluate(SHOWN);
      const at = `${a.page} in ${tag}`;
      // A fault does not stop the run: one run names them all.
      const same = (name, is, want) => JSON.stringify(is) === JSON.stringify(want) || faults.push(`${at}: ${name}: ${JSON.stringify(is)}, not ${JSON.stringify(want)}`);
      same("language, direction, line, no reload", [s.tag, s.lang, s.dir, s.note, s.same], [tag, lang, tag === "ar" ? "rtl" : "ltr", true, true]);
      same("the setting stays", await evaluate(`document.getElementById(${JSON.stringify(field)}).value`), value);
      same("the same findings", s.rules, english.rules);
      same("the address", s.search.slice(1).split("&").sort(), [...(address ? [address] : []), `lang=${tag}`].sort());
      if (s.lead === english.lead) faults.push(`${at}: the first paragraph is in English`);
      if (s.missing) faults.push(`${at}: no entry for ${JSON.stringify(s.missing.split("\n"))}`);
      for (const over of await evaluate(OVER)) faults.push(`${at}, 360 px: ${over}`);
      // A table stays in the column of the page, on a wide screen and on a tablet.
      for (const width of [1280, 800]) {
        await size(width);
        for (const table of await evaluate(TABLES)) faults.push(`${at}, ${width} px: ${table}`);
      }
      await size(360);
      const still = [...new Set(await evaluate(SENTENCES))].filter((x) => sentences.has(x));
      if (still.length) faults.push(`${at}: in English still: ${JSON.stringify(still)}`);
    }
    await choose("en");
    const back = await evaluate(SHOWN);
    assert.deepEqual([back.lead, back.rules, back.note, back.lang, back.dir], [english.lead, english.rules, false, "en", "ltr"], "English again");

    for (const fault of faults) console.error(fault);
    if (a.shots) await pictures({ ...a, api, evaluate, size, choose, tags: shots });
    await api.send("Emulation.clearDeviceMetricsOverride");
    assert.equal(faults.length, 0, `${faults.length} faults, named above`);

    await choose("en");
    const kept = await checkKept({ page: a.page, evaluate, until, checked, choose });
    const wrong = a.page === "machinability" ? `; ${await checkWrong({ api, evaluate, until, checked, choose })}` : "";

    // The address wins over the kept choice, and that over the browser's languages.
    await choose("nl");
    assert.equal((await open("", "nl")).lead !== english.lead, true, "the choice is kept");
    const given = await open(`?lang=de${address && `&${address}`}`, "de");
    assert.deepEqual([given.lang, given.note, given.catalogs], ["de", true, ["page-de.json"]], "only the chosen language is loaded");
    if (address) assert.equal(await evaluate(`document.getElementById("machine").value`), address.split("=")[1], "the press of the address too");
    await evaluate(`localStorage.clear()`);
    await reader("xx,fr-CA,fr,en");
    assert.equal((await open("", "fr")).lang, "fr", "the first visit has the language of the browser");

    assert.deepEqual(errors, [], "the console stays clean");
    console.log(`${a.page}: ${tags.length} languages, each text has its words and fits 360 px; ${english.rules.length} cards of findings in each; the address, the kept choice and the browser's language; ${kept}${wrong}`);
  } finally {
    clearTimeout(watchdog);
    ws?.close();
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

// The whole page in `tags`, at each width in light and dark, in pieces of 2400 px.
async function pictures({ shots, page, api, evaluate, size, choose, tags }) {
  await mkdir(shots, { recursive: true });
  for (const tag of tags) {
    await choose(tag);
    for (const width of WIDTHS) {
      await size(width);
      for (const scheme of ["light", "dark"]) {
        await evaluate(`document.querySelector('#theme button[value="${scheme}"]').click(); document.fonts.ready.then(() => scrollTo(0, 0))`);
        await sleep(300);
        const height = await evaluate(`document.documentElement.scrollHeight`);
        for (let y = 0, n = 1; y < height; y += 2400, n += 1) {
          const clip = { x: 0, y, width, height: Math.min(2400, height - y), scale: 1 };
          const { data } = await api.send("Page.captureScreenshot", { format: "jpeg", quality: 80, captureBeyondViewport: true, clip });
          await writeFile(join(shots, `${page}-${tag}-${width}-${scheme}-${n}.jpg`), Buffer.from(data, "base64"));
        }
      }
    }
  }
  await evaluate(`document.querySelector('#theme button[value="auto"]').click()`);
}

main().catch((e) => {
  console.error(`the language test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
