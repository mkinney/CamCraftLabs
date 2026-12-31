// Headless-browser smoke test of the built moldability page (CamCraftLabs#428). Opens the page in
// Google Chrome or Chromium (headless, WebGL in software), runs the example parts and checks: the
// findings of data/mold/expected.json, the 3D view drew the part without a WebGL error, each card
// has its pictures, choosing a finding marks its faces, a dropped STEP and STL, SolidCraft designs
// (CamCraftLabs#430, smoke-designs.mjs), the casting process, a part from a link (CamCraftLabs#429,
// needs the network), and a clean console (no errors, no CSP violations). Also run on the site's
// deployed form, with versioned links. The browser part and the drop are the machinability page's
// test files.
// <site-dir> is the Labs site, or only its two folders that this page needs: moldability/ (the page)
// and machinability/design-reader/ (build.sh says how to make them). On the whole site the shared top
// bar (CamCraftLabs#427) must load from the site root and its button switch the theme; --no-bar is
// for the two folders alone. No npm packages: Node 22+.
// Usage: node crates/moldability-web/web/smoke.mjs <site-dir> [--path <folder/>] [--no-bar] [--chrome <path>]

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { close, connect, findChrome, launch, sleep } from "../../machinability-web/web/chrome.mjs";
import { LEAVE_IN_PAGE, dropAndRead } from "../../machinability-web/web/smoke-drop.mjs";
import { MOLD_PART, checkLink } from "../../machinability-web/web/smoke-link.mjs";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { checkDesigns } from "./smoke-designs.mjs";
import { checkPour } from "./smoke-pour.mjs";
import { checkPressLoad } from "./smoke-press-load.mjs";
import { checkPresses } from "./smoke-presses.mjs";

const DATA = resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/mold");

// A box of 10 x 10 x 10 as a text STL, for the STL drop.
function boxStl() {
  const c = (i) => [i & 1 ? 10 : 0, i & 2 ? 10 : 0, i & 4 ? 10 : 0].join(" ");
  const quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
  const facets = quads.flatMap(([a, b, d, e]) => [[a, b, d], [a, d, e]]);
  const text = facets.map((f) => `facet normal 0 0 0\nouter loop\n${f.map((i) => `vertex ${c(i)}`).join("\n")}\nendloop\nendfacet`);
  return `solid box\n${text.join("\n")}\nendsolid box\n`;
}

// What the page shows. Run in the page.
const SHOWN = `(() => {
  const c = document.getElementById("view");
  const cards = [...document.querySelectorAll("#findings > li.finding")];
  const rules = {};
  for (const li of cards) {
    const r = li.querySelector(".rule").textContent;
    rules[r] = (rules[r] ?? 0) + Number(li.dataset.places);
  }
  return {
    status: document.getElementById("status").textContent,
    rules, cards: cards.length,
    pictures: cards.every((li) => li.querySelector("svg.closeup") && li.querySelector("svg.sketch")),
    sources: cards.every((li) => li.querySelector("details.sources li")),
    shown: !document.getElementById("workspace").hidden && c.clientWidth > 0,
    facts: document.getElementById("facts").textContent,
    file: document.getElementById("file-name").textContent,
    triangles: Number(c.dataset.triangles), glError: Number(c.dataset.glError),
  };
})()`;

async function main() {
  const argv = process.argv.slice(2);
  const at = argv.indexOf("--chrome");
  const given = at >= 0 ? argv.splice(at, 2)[1] : (process.env.CHROME_PATH ?? null);
  const pathAt = argv.indexOf("--path");
  const path = pathAt >= 0 ? argv.splice(pathAt, 2)[1] : "moldability/";
  const barAt = argv.indexOf("--no-bar");
  const withBar = barAt < 0 || !argv.splice(barAt, 1);
  assert.ok(argv[0], "usage: node smoke.mjs <site-dir> [--path <folder/>] [--no-bar] [--chrome <path>]");
  const { PLUGIN_TIP: tip } = await import(pathToFileURL(join(resolve(argv[0]), path, "design-file.js")).href);
  const expected = JSON.parse(await readFile(join(DATA, "expected.json"), "utf8")).parts;
  const { server, url: root } = await startServer(resolve(argv[0]));
  const url = new URL(path, root).href;
  let browser = null;
  let ws = null;
  const errors = [];
  const watchdog = setTimeout(() => (console.error("smoke test timed out"), process.exit(1)), 480_000);
  try {
    browser = await launch(findChrome(given));
    const conn = await connect(browser);
    ws = conn.ws;
    const api = conn.api;
    api.on((m) => {
      if (m.method === "Runtime.exceptionThrown") errors.push(`uncaught: ${m.params.exceptionDetails.exception?.description}`);
      if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") errors.push(`console.error: ${m.params.args.map((x) => x.value ?? x.description).join(" ")}`);
      if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(`${m.params.entry.source}: ${m.params.entry.text}`);
    });
    await api.send("Runtime.enable");
    await api.send("Log.enable");
    const evaluate = async (expression) => {
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }).catch(() => null);
      return r?.result?.value ?? null;
    };
    const until = async (test, what, ms = 60_000) => {
      let s = "";
      for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(100)) {
        s = (await evaluate(`document.getElementById("status")?.textContent ?? ""`)) ?? "";
        if (test(s)) return s;
      }
      throw new Error(`${what}: no result in ${ms / 1000} s (status: ${s})`);
    };
    const done = (name, ms) => until((s) => (s.startsWith(`${name}: `) && s.includes("(checked in")) || s.startsWith("Cannot"), name, ms);
    // The part is shown with the findings of expected.json, drawn, each card with its pictures.
    const expectPart = async (name, rules, ms) => {
      await done(name, ms);
      const r = await evaluate(SHOWN);
      assert.deepEqual(r.rules, rules, `${name}: ${JSON.stringify(r)}`);
      assert.ok(r.shown && r.triangles > 0 && r.pictures && r.sources, `${name}: ${JSON.stringify(r)}`);
      assert.equal(r.glError, 0, `${name}: no WebGL error`);
      assert.ok(r.file.includes(name), r.file);
      return r;
    };
    // Gives what the page shows right after the drop, before a check can end.
    const drop = async (name, bytes) => {
      await evaluate(`document.getElementById("status").textContent = "waiting"`);
      const r = await evaluate(`(${dropAndRead(SHOWN)})("body", ${JSON.stringify(name)}, ${JSON.stringify(Buffer.from(bytes).toString("base64"))})`);
      assert.deepEqual(r.drop, { enter: true, over: true, litWhileOver: true, dropTaken: true, litAfterDrop: false }, `drop of ${name}`);
      return r.after;
    };

    await api.send("Page.navigate", { url });
    const ready = await until((s) => s.startsWith("Ready") || s.startsWith("The checker did not load"), "loading");
    assert.equal(ready, "Ready. Drop a STEP or STL file or a SolidCraft design, or choose one.", "the checker loads and WebGL is on");

    // The shared top bar: styled, this page marked, and its button presses the page's own buttons.
    if (withBar) {
      const bar = await evaluate(`(() => {
        const b = document.getElementById("labs-theme");
        const theme = () => document.documentElement.dataset.themeEffective;
        const before = theme();
        b?.click();
        const after = theme();
        b?.click();
        return {
          styled: !!b && getComputedStyle(document.getElementById("labs-bar")).display === "flex",
          here: document.querySelector('#labs-bar a[aria-current="page"]')?.textContent ?? null,
          switched: !!before && !!after && before !== after, back: theme() === before,
        };
      })()`);
      assert.deepEqual(bar, { styled: true, here: "moldability", switched: true, back: true }, "the shared top bar");
    }

    await evaluate(`document.getElementById("example").click()`);
    const first = await expectPart("undercut.step", expected.undercut.rules);
    const marked = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.ok(marked > 0, "the first finding marks faces in the view");
    await evaluate(`document.getElementById("example-boss").click()`);
    await expectPart("boss.step", expected.boss.rules);

    // Gravity casting: the list of metals follows the process, and "Check again" uses it.
    const metal = await evaluate(`(() => {
      const p = document.getElementById("process");
      p.value = "gravity-permanent";
      p.dispatchEvent(new Event("change"));
      const m = document.getElementById("material");
      m.value = "aluminium-a356";
      document.getElementById("status").textContent = "waiting";
      document.getElementById("again").click();
      return [p.value, m.value];
    })()`);
    assert.deepEqual(metal, ["gravity-permanent", "aluminium-a356"]);
    await expectPart("boss.step", expected["cast-boss"].rules);
    const poured = await checkPour({ api, evaluate });
    const plastic = await evaluate(`(() => {
      const p = document.getElementById("process");
      p.value = "injection";
      p.dispatchEvent(new Event("change"));
      return document.getElementById("material").value;
    })()`);
    assert.equal(plastic, "pp", "the default plastic is back");

    // Another language (CamCraftLabs#1107): the same findings in other words, and English again.
    const language = async (tag) => {
      await evaluate(`(() => {
        const l = document.getElementById("language");
        l.value = ${JSON.stringify(tag)};
        document.getElementById("status").textContent = "waiting";
        l.dispatchEvent(new Event("change"));
      })()`);
      await expectPart("boss.step", expected.boss.rules);
      return evaluate(`[document.getElementById("problems").textContent, document.getElementById("findings").lang, document.getElementById("process").selectedOptions[0].textContent, document.getElementById("process").value]`);
    };
    const german = await language("de");
    // What a screen reader speaks as German holds none of the page's own words.
    const spoken = await evaluate(`(() => {
      const walk = document.createTreeWalker(document.getElementById("workspace"), NodeFilter.SHOW_TEXT);
      const out = [];
      while (walk.nextNode()) if (walk.currentNode.parentElement.closest("[lang]").lang === "de") out.push(walk.currentNode.textContent.trim());
      return out.filter(Boolean);
    })()`);
    assert.ok(spoken.length > 5, spoken.join(" | "));
    assert.deepEqual(spoken.filter((t) => /^(:? ?\d+ places|; limit|Trade-off:|no safe fix|The \d+ places|Place \d|This finding|Fix:|Where:|Measured:|Why it matters:|Sources)/.test(t)), []);
    assert.equal(await evaluate(`document.getElementById("machine").lang + document.getElementById("machine").options[0].lang`), "deen");
    const english = await language("en");
    assert.equal(await evaluate(`document.getElementById("pour").hidden`), true, "a molding has no advice for the pour");
    assert.deepEqual([german[1], german[3], english[1], english[3]], ["de", "injection", "en", "injection"]);
    assert.ok(german[0] !== english[0] && german[2] !== english[2], `${german} / ${english}`);

    await drop("rib.step", await readFile(join(DATA, "parts/rib.step")));
    await expectPart("rib.step", expected.rib.rules);
    await drop("clean.step", await readFile(join(DATA, "parts/clean.step")));
    await expectPart("clean.step", {});
    assert.equal(await evaluate(`document.getElementById("problems").textContent`), "Score 100 of 100: ready. No findings");
    await drop("box.stl", boxStl());
    await done("box.stl");
    const stl = await evaluate(SHOWN);
    assert.match(stl.facts, /Part size 10\.0 x 10\.0 x 10\.0 mm\. Read as millimetres: .* Faces: 6 \(6 plane\)/, JSON.stringify(stl));
    assert.ok(stl.rules["MOLD-DRAFT"] > 0 && stl.triangles === 12, JSON.stringify(stl));

    // A setting that is no number: the message, and not the result of the file before.
    await evaluate(`document.getElementById("parting").value = "x"`);
    await drop("clean.step", await readFile(join(DATA, "parts/clean.step")));
    await until((s) => s.startsWith("Parting plane height"), "a bad setting");
    const bad = await evaluate(SHOWN);
    assert.deepEqual([bad.cards, bad.shown], [0, false], "a bad setting clears the last result");
    await evaluate(`document.getElementById("parting").value = ""`);
    await drop("rib.step", await readFile(join(DATA, "parts/rib.step")));
    await expectPart("rib.step", expected.rib.rules);

    const designs = await checkDesigns({ evaluate, drop, until, expectPart, shown: () => evaluate(SHOWN), expected, tip });

    // A file that the page does not take gets a message, and clears the last result.
    await drop("notes.txt", "x");
    const other = await evaluate(SHOWN);
    assert.match(other.status, /^notes\.txt is not a STEP or STL file or a SolidCraft design\./);
    assert.deepEqual([other.cards, other.shown], [0, false], "notes.txt clears the last result");
    assert.deepEqual(await evaluate(LEAVE_IN_PAGE), { overChild: true, afterLeave: false }, "the page highlight while a file is dragged");

    const presses = await checkPresses({ api, evaluate, until, url });
    const pressLoad = await checkPressLoad({ api, evaluate, until, url, errors });

    // A part from a link (CamCraftLabs#429): rib.step of this repository from raw GitHub, by ?url= and
    // by the box, its design, and a site that refuses. Last, as it loads the page anew.
    const entries = (rules) => Object.entries(rules).sort(([a], [b]) => a.localeCompare(b));
    const linkShown = async () => {
      const r = await evaluate(`(() => {
        const s = ${SHOWN};
        return { rules: s.rules, scoreShown: !document.getElementById("summary").hidden, again: !document.getElementById("again").disabled };
      })()`);
      return { ...r, rules: entries(r.rules) };
    };
    const linked = await checkLink({
      api, evaluate, until, shown: linkShown, errors, url, want: entries(expected.rib.rules), part: MOLD_PART,
      done: (s, name) => s.startsWith(`${name}: `) && s.includes("(checked in"), tip,
    });

    assert.equal(errors.length, 0, `the console must stay clean:\n  ${errors.join("\n  ")}`);
    console.log(`browser: headless; ${first.status} view: ${first.triangles} triangles, ${marked} face(s) marked by the first finding`);
    console.log(poured);
    console.log(designs);
    console.log(presses);
    console.log(pressLoad);
    console.log(linked);
    console.log("smoke test passed");
  } finally {
    clearTimeout(watchdog);
    ws?.close();
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

main().catch((e) => {
  console.error(`smoke test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
