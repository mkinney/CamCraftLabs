// Headless-Chrome test of the light and dark theme (CamCraftLabs#270). Serves the build folder and
// checks, with the system setting emulated light and dark (prefers-color-scheme):
// - Auto follows the system, also when the system setting changes while the page is open;
// - the Auto / Light / Dark toggle switches the theme, and the choice survives a reload;
// - every visible text meets WCAG AA contrast (4.5:1) against what is behind it, in each theme;
// - the 3D view takes its colours from the theme, the legend shows the same colours, and each
//   severity colour and the chosen-finding yellow keep 3:1 against the view background, also at
//   the darkest shading of a marked face;
// - the close-up and the sketch of a finding card (CamCraftLabs#269, inline SVG) follow the theme.
// With --path <folder/> the build folder is the whole Labs site and the page is in that folder of it,
// as deployed: the page must load the shared top bar (CamCraftLabs#427) from the site root, the bar's
// button must switch this page's theme, and the choice must hold on the home page.
// With --static <page.html> (from `machinability render <part> --page`) it checks that page too:
// no script and no toggle, it follows prefers-color-scheme, its text meets 4.5:1 and its pictures
// follow the theme. Contrast is the WCAG contrast ratio of the sRGB relative luminances, with the
// limits that CamCraftLabs#270 names (4.5:1 for text, 3:1 for the view colours).
// Usage: node theme-test.mjs <build-dir> [--path <folder/>] [--static <page.html>] [--chrome <path>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";

// Shared page-side helpers: colour parsing, relative luminance and contrast ratio, the backdrop of an element.
const LIB = `
  const parse = (s) => {
    const m = /rgba?\\(([^)]+)\\)/.exec(s ?? "");
    if (!m) return null;
    const p = m[1].split(/[\\s,/]+/).filter(Boolean).map(Number);
    return [p[0], p[1], p[2], p.length > 3 ? p[3] : 1];
  };
  const lum = ([r, g, b]) => {
    const f = (c) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])).concat(1);
  const ratio = (a, b) => {
    const [x, y] = [lum(a), lum(b)].sort((p, q) => p - q);
    return (y + 0.05) / (x + 0.05);
  };
  const backdrop = (el) => {
    const layers = [];
    for (let e = el; e; e = e.parentElement) {
      const c = parse(getComputedStyle(e).backgroundColor);
      if (c && c[3] > 0) {
        layers.push(c);
        if (c[3] >= 1) break;
      }
    }
    let base = [255, 255, 255, 1];
    for (let i = layers.length - 1; i >= 0; i--) base = over(layers[i], base);
    return base;
  };
  const name = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");
`;

// Every visible text: elements with their own text, form fields and their placeholders, the
// drag overlay, and the numbers on the dots of a picture. Hidden sections are shown for the audit
// (and an example "gone" line is added), so that every text style of the page is measured.
const AUDIT = `(() => {${LIB}
  const hidden = [...document.querySelectorAll("[hidden]")];
  hidden.forEach((e) => (e.hidden = false));
  // The text behind "More" in the drop box (CamCraftLabs#330) is measured open.
  const more = document.getElementById("sc-more");
  const moreWasOpen = more?.open;
  if (more) more.open = true;
  const fixLines = document.getElementById("fix-lines");
  // One legend kind turned off, so the struck-through style is measured too.
  const off = document.querySelector('.legend button.kind[aria-pressed="true"]');
  off?.click();
  const gone = fixLines ? fixLines.appendChild(Object.assign(document.createElement("li"), { className: "gone", textContent: "Gone: example" })) : null;
  const out = { checked: 0, worst: Infinity, fails: [] };
  // The opacity of an element and its ancestors fades its text too.
  const opacity = (el) => {
    let o = 1;
    for (let e = el; e; e = e.parentElement) o *= Number(getComputedStyle(e).opacity);
    return o;
  };
  const check = (what, fg, bg, need = 4.5, el = null) => {
    if (el) fg = [fg[0], fg[1], fg[2], fg[3] * opacity(el)];
    const r = ratio(over(fg, bg), bg);
    out.checked += 1;
    out.worst = Math.min(out.worst, r);
    if (r < need) out.fails.push(what + " " + r.toFixed(2));
  };
  for (const e of document.body.querySelectorAll("*")) {
    if (e.closest("svg, canvas, script, style") || e.disabled || !e.getClientRects().length) continue;
    const s = getComputedStyle(e);
    if (s.visibility !== "visible") continue;
    const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    const field = /^(INPUT|SELECT|TEXTAREA)$/.test(e.tagName) && e.type !== "file";
    if (own || field) check(name(e), parse(s.color), backdrop(e), 4.5, e);
    if (field && e.placeholder) check(name(e) + "::placeholder", parse(getComputedStyle(e, "::placeholder").color), backdrop(e), 4.5, e);
  }
  for (const t of document.querySelectorAll("svg text.mv-num")) {
    const dot = t.parentElement.querySelector("circle");
    check("dot number", parse(getComputedStyle(t).fill), parse(getComputedStyle(dot).fill));
  }
  if (document.getElementById("drop")) {
    document.body.classList.add("dragging");
    const a = getComputedStyle(document.body, "::after");
    check("drag overlay", parse(a.color), over(parse(a.backgroundColor), backdrop(document.body)));
    document.body.classList.remove("dragging");
  }
  // The words of the top of the page (CamCraftLabs#330): the same in every theme.
  out.intro = ["p.lead", "p.examples", "p.privacy", "#drop label", "#drop-hint", "#sc-note"]
    .map((s) => document.querySelector(s)?.innerText ?? null);
  if (more) more.open = moreWasOpen;
  gone?.remove();
  hidden.forEach((e) => (e.hidden = true));
  off?.click();
  out.offKind = off ? off.getAttribute("aria-pressed") === "true" : null;
  return out;
})()`;

// The colours the 3D view drew with, against its background and the legend.
const VIEW = `(() => {${LIB}
  const c = document.getElementById("view");
  const pal = JSON.parse(c.dataset.palette);
  const floor = Number(c.dataset.floor);
  const bg = parse(getComputedStyle(c).backgroundColor);
  const out = { bg, floor, contrast: {}, legend: {} };
  for (const k of ["unsafe", "will_fail", "costly", "note", "selected"]) {
    const full = pal[k].map((x) => Math.round(x * 255)).concat(1);
    const dark = pal[k].map((x) => Math.round(x * 255 * floor)).concat(1);
    out.contrast[k] = Math.min(ratio(full, bg), ratio(dark, bg));
    const sw = parse(getComputedStyle(document.querySelector("#pane .sw." + k)).backgroundColor);
    out.legend[k] = sw.slice(0, 3).every((v, i) => v === full[i]);
  }
  // The swatches of the key under the view (CamCraftLabs#333) are the view's colours too.
  out.key = [...document.querySelectorAll("#view-key .sw")].map((s) => {
    const want = pal[s.classList[1]].map((x) => Math.round(x * 255));
    return parse(getComputedStyle(s).backgroundColor).slice(0, 3).every((v, i) => v === want[i]);
  });
  // The name of the checked file under the chooser is a text of its own, measured by AUDIT.
  out.fileName = document.getElementById("file-name").textContent;
  return out;
})()`;

// The real close-up and sketch of the first finding card (CamCraftLabs#269, inline SVG): the paper
// of each, every colour that the sketch draws with, and every label on the paper must follow the
// theme. dark: the theme in force. In the dark theme no drawn colour may show as drawn (each has
// its own dark value, pictures.rs PICTURE_COLOURS); in both, every label keeps 4.5:1 on the paper.
const PICTURE = (dark) => `(() => {${LIB}
  const card = document.querySelector("#findings li.finding");
  const pics = [...card.querySelectorAll(".pics > svg")];
  const root = getComputedStyle(document.documentElement);
  const bgHex = root.getPropertyValue("--pic-bg").trim();
  const paperWant = [1, 3, 5].map((i) => parseInt(bgHex.slice(i, i + 2), 16));
  const out = { kinds: pics.map((p) => p.getAttribute("class")), papers: [], fails: [], labels: 0, colours: 0 };
  const hex = (c) => "#" + c.slice(0, 3).map((v) => v.toString(16).padStart(2, "0")).join("");
  for (const svg of pics) {
    const paper = parse(getComputedStyle(svg.querySelector("rect")).fill);
    out.papers.push(paper.slice(0, 3).join(",") === paperWant.slice(0, 3).join(","));
    const drawn = svg.getAttribute("class") === "sketch" ? [...svg.querySelectorAll("[fill^='#'], [stroke^='#']")] : [];
    for (const e of drawn) {
      for (const attr of ["fill", "stroke"]) {
        const want = e.getAttribute(attr);
        if (!want?.startsWith("#")) continue;
        out.colours += 1;
        const got = hex(parse(getComputedStyle(e)[attr]));
        if (${dark} && got === want.toLowerCase()) out.fails.push(e.tagName + " " + attr + " " + want + " shows " + got);
      }
    }
    for (const t of svg.querySelectorAll("text")) {
      out.labels += 1;
      const r = ratio(parse(getComputedStyle(t).fill), paper);
      if (r < 4.5) out.fails.push("label " + JSON.stringify(t.textContent) + " " + r.toFixed(2));
    }
  }
  return out;
})()`;


function args(argv) {
  const out = { dir: null, path: "", page: null, chrome: process.env.CHROME_PATH ?? null };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--chrome") out.chrome = argv[++i];
    else if (argv[i] === "--path") out.path = argv[++i];
    else if (argv[i] === "--static") out.page = resolve(argv[++i]);
    else out.dir = resolve(argv[i]);
  }
  assert.ok(out.dir, "usage: node theme-test.mjs <build-dir> [--path <folder/>] [--static <page.html>] [--chrome <path>]");
  return out;
}

async function main() {
  const a = args(process.argv.slice(2));
  const chrome = findChrome(a.chrome);
  const { server, url: root } = await startServer(a.dir);
  const url = new URL(a.path, root).href;
  let browser = null;
  let ws = null;
  const errors = [];
  const report = [];
  let intro = null; // the top-of-page text in the first theme audited
  const watchdog = setTimeout(() => {
    console.error("theme test timed out");
    process.exit(1);
  }, 240_000);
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
    const until = async (test, what) => {
      for (const deadline = Date.now() + 60_000; Date.now() < deadline; await sleep(100)) {
        const v = await evaluate(`document.readyState === "complete" ? (document.getElementById("status")?.textContent ?? "") : ""`).catch(() => "");
        if (v && test(v)) return v;
      }
      throw new Error(`${what}: no result in 60 s`);
    };
    const open = async () => {
      await api.send("Page.navigate", { url });
      await until((s) => s.startsWith("Ready") || s.startsWith("The reader did not load"), "loading");
    };
    const example = async () => {
      await evaluate(`document.getElementById("example").click()`);
      await until((s) => /^example\.step: /.test(s) || s.startsWith("Cannot check"), "the example part");
      await evaluate(`document.querySelector("#findings li").click()`);
    };
    const state = () =>
      evaluate(`(() => {${LIB}
        const r = document.documentElement;
        return {
          choice: r.dataset.themeChoice ?? null, attr: r.dataset.theme ?? null, effective: r.dataset.themeEffective ?? null,
          pressed: [...document.querySelectorAll("#theme button")].filter((b) => b.getAttribute("aria-pressed") === "true").map((b) => b.value),
          stored: localStorage.getItem("machinability-theme"),
          dark: lum(parse(getComputedStyle(document.body).backgroundColor)) < 0.2,
        };
      })()`);
    const click = (value) => evaluate(`document.querySelector('#theme button[value="${value}"]').click()`);
    const expectTheme = async (want, where) => {
      // A change of the system setting reaches the page as an event: give it a moment.
      let s = await state();
      for (let i = 0; i < 30 && s.effective !== want.effective; i += 1) {
        await sleep(100);
        s = await state();
      }
      assert.equal(s.choice, want.choice, `${where}: choice`);
      assert.deepEqual(s.pressed, [want.choice], `${where}: the pressed button`);
      assert.equal(s.effective, want.effective, `${where}: theme in force`);
      assert.equal(s.dark, want.effective === "dark", `${where}: the page background is ${want.effective}`);
      if (want.stored !== undefined) assert.equal(s.stored, want.stored, `${where}: localStorage`);
      return s;
    };
    // Contrast of the text and of the 3D view, legend and pictures in the theme now in force.
    const audit = async (where) => {
      const t = await evaluate(AUDIT);
      assert.ok(t.checked > 40, `${where}: only ${t.checked} texts measured`);
      assert.deepEqual(t.fails, [], `${where}: text below 4.5:1`);
      assert.ok(t.intro.every((x) => x && x.trim().length > 0), `${where}: the top of the page: ${JSON.stringify(t.intro)}`);
      intro ??= t.intro;
      assert.deepEqual(t.intro, intro, `${where}: the same text at the top of the page in every theme`);
      const v = await evaluate(VIEW);
      for (const [k, r] of Object.entries(v.contrast)) assert.ok(r >= 3, `${where}: ${k} on the view background ${r.toFixed(2)} < 3`);
      for (const [k, same] of Object.entries(v.legend)) assert.ok(same, `${where}: the legend colour of ${k} is not the view's`);
      assert.deepEqual(v.key, [true, true, true], `${where}: the three swatches of the view key are the view's colours`);
      assert.equal(v.fileName, "Checking: example.step", `${where}: the file name under the chooser`);
      const dark = (await state()).effective === "dark";
      const p = await evaluate(PICTURE(dark));
      assert.deepEqual(p.kinds, ["closeup", "sketch"], `${where}: the card pictures are inline SVG`);
      assert.deepEqual(p.papers, [true, true], `${where}: the picture paper is --pic-bg`);
      assert.ok(p.colours > 3 && p.labels > 0, `${where}: ${p.colours} sketch colours, ${p.labels} labels checked`);
      assert.deepEqual(p.fails, [], `${where}: picture colours follow the theme`);
      const worstView = Math.min(...Object.values(v.contrast));
      report.push(`${where}: ${t.checked} texts, lowest ${t.worst.toFixed(2)}:1; view colours lowest ${worstView.toFixed(2)}:1 at shading ${v.floor}; card pictures: ${p.colours} colours, ${p.labels} labels`);
      return v;
    };

    // 1. Auto, system light: light theme. Then the system turns dark while the page is open.
    await system("light");
    await api.send("Page.navigate", { url });
    await until((s) => s.length > 0, "first load");
    await evaluate(`localStorage.clear()`);
    await open();
    await expectTheme({ choice: "auto", effective: "light", stored: null }, "auto, system light");
    await example();
    const lightView = await audit("auto, system light");
    await system("dark");
    await expectTheme({ choice: "auto", effective: "dark" }, "auto, system turned dark");
    const darkView = await audit("auto, system dark");
    assert.notDeepEqual(lightView.bg, darkView.bg, "the view background changes with the theme");

    // 2. The toggle: Light under a dark system, kept over a reload.
    await click("light");
    await expectTheme({ choice: "light", effective: "light", stored: "light" }, "Light chosen, system dark");
    await open();
    await expectTheme({ choice: "light", effective: "light", stored: "light" }, "Light after reload, system dark");
    await example();
    await audit("Light chosen, system dark");

    // 3. Dark under a light system, kept over a reload.
    await system("light");
    await click("dark");
    await expectTheme({ choice: "dark", effective: "dark", stored: "dark" }, "Dark chosen, system light");
    await open();
    await expectTheme({ choice: "dark", effective: "dark", stored: "dark" }, "Dark after reload, system light");
    await example();
    await audit("Dark chosen, system light");

    // 4. Back to Auto: follows the system again, also after a reload.
    await click("auto");
    await expectTheme({ choice: "auto", effective: "light", stored: "auto" }, "Auto chosen, system light");
    await open();
    await expectTheme({ choice: "auto", effective: "light", stored: "auto" }, "Auto after reload, system light");
    await system("dark");
    await expectTheme({ choice: "auto", effective: "dark", stored: "auto" }, "Auto after reload, system dark");

    // 5. The shared top bar of the site: its button presses this page's own Light and Dark buttons.
    if (a.path) {
      const bar = () =>
        evaluate(`(() => {
          const b = document.getElementById("labs-theme");
          return { label: b?.getAttribute("aria-label"), styled: !!b && getComputedStyle(document.getElementById("labs-bar")).display === "flex" };
        })()`);
      const press = () => evaluate(`document.getElementById("labs-theme").click()`);
      assert.deepEqual(await bar(), { label: "Switch to light theme", styled: true }, "the top bar, dark");
      await press();
      await expectTheme({ choice: "light", effective: "light", stored: "light" }, "top bar pressed, system dark");
      assert.deepEqual(await bar(), { label: "Switch to dark theme", styled: true }, "the top bar, light");
      await system("light");
      await press();
      await expectTheme({ choice: "dark", effective: "dark", stored: "dark" }, "top bar pressed again, system light");
      await api.send("Page.navigate", { url: root });
      for (let i = 0; i < 100 && (await evaluate(`document.readyState === "complete" && location.href`)) !== root; i += 1) await sleep(100);
      assert.deepEqual(await bar(), { label: "Switch to light theme", styled: true }, "the top bar of the home page, Dark chosen before");
      assert.ok((await state()).dark, "the home page keeps the Dark choice");
      report.push("top bar: its button switches the page and the page's own buttons; the choice holds on the home page");
    }

    // 6. The static page of `render --page`: the system setting (no data-theme is set here).
    if (a.page) {
      for (const scheme of ["light", "dark"]) {
        await system(scheme);
        await api.send("Page.navigate", { url: pathToFileURL(a.page).href });
        for (let i = 0; i < 100 && (await evaluate("document.readyState")) !== "complete"; i += 1) await sleep(100);
        const s = await evaluate(`(() => {${LIB}
          const bg = getComputedStyle(document.querySelector("svg .mv-bg")).fill;
          // The close-up and the sketch of each finding (.cp): paper and labels follow the theme.
          const cps = [...document.querySelectorAll(".cp svg")];
          const papers = cps.map((s) => parse(getComputedStyle(s.querySelector("rect")).fill));
          const labels = cps.flatMap((s, i) => [...s.querySelectorAll("text")].map((t) => ratio(parse(getComputedStyle(t).fill), papers[i])));
          return { scripts: document.scripts.length, toggle: !!document.getElementById("theme"),
            dark: lum(parse(getComputedStyle(document.body).backgroundColor)) < 0.2, pic: lum(parse(bg)) < 0.2,
            dots: document.querySelectorAll("svg text.mv-num").length,
            cps: cps.length, cpDark: papers.filter((p) => lum(p) < 0.2).length, labels: labels.length, worstLabel: Math.min(...labels) };
        })()`);
        const where = `static page, system ${scheme}`;
        assert.deepEqual([s.scripts, s.toggle], [0, false], `${where}: no script and no toggle`);
        assert.equal(s.dark, scheme === "dark", `${where}: the page background`);
        assert.equal(s.pic, scheme === "dark", `${where}: the picture background`);
        assert.ok(s.dots > 0, `${where}: the pictures have numbered dots`);
        assert.ok(s.cps > 0 && s.labels > 0, `${where}: close-ups and sketches: ${JSON.stringify(s)}`);
        assert.equal(s.cpDark, scheme === "dark" ? s.cps : 0, `${where}: the close-up and sketch paper`);
        assert.ok(s.worstLabel >= 4.5, `${where}: a sketch label at ${s.worstLabel.toFixed(2)}:1`);
        const t = await evaluate(AUDIT);
        assert.deepEqual(t.fails, [], `${where}: text below 4.5:1`);
        assert.ok(t.checked > 10, `${where}: only ${t.checked} texts measured`);
        report.push(`${where}: ${t.checked} texts (with ${s.dots} dot numbers), lowest ${t.worst.toFixed(2)}:1`);
      }
    }

    assert.equal(errors.length, 0, `the console must stay clean:\n  ${errors.join("\n  ")}`);
    for (const line of report) console.log(line);
    console.log("toggle: Auto follows the system (also when it changes), Light and Dark override it, each choice survives a reload");
    console.log("theme test passed");
  } finally {
    clearTimeout(watchdog);
    ws?.close();
    if (browser) await close(browser);
    server.close();
    server.closeAllConnections();
  }
}

main().catch((e) => {
  console.error(`theme test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
