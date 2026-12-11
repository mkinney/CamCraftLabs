// Headless-browser smoke test of the built page (CamCraftLabs#97). Serves the build folder, opens
// the page in Google Chrome or Chromium (headless, WebGL in software), loads the example part and
// checks in a real browser: the score, the findings, the 3D view drew the whole mesh without a
// WebGL error, the finding card (bold labels, pictures, fixes, then the sources with links),
// choosing a finding or its close-up marks its faces, and the console stays clean (no errors, no
// CSP violations). Original design on the DevTools protocol (Google's public debugging interface),
// like crates/nclint-web/web/smoke.mjs, whose static server it uses; the browser part is in
// chrome.mjs. No npm packages: Node 22+.
// Usage: node crates/machinability-web/web/smoke.mjs <build-dir> [--chrome <path>] [--shot <file.png>]

import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { close, connect, findChrome, launch, sleep } from "./chrome.mjs";
import { checkBoxes } from "./smoke-boxes.mjs";
import { checkDesigns } from "./smoke-designs.mjs";
import { checkLayout, checkList, checkScoreTable } from "./smoke-list.mjs";
// Test parts of the repository for the drop and choose tests (CamCraftLabs#260).
const DATA = resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability");

// The page-side half of a drop: a real DataTransfer with one File, given as DragEvents to the
// element of `selector` (they bubble to the window as in a browser drag). Returns what the page did
// at each step. Run in the page with Runtime.evaluate.
const DROP_IN_PAGE = `(selector, name, b64) => {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i += 1) bytes[i] = bin.charCodeAt(i);
  const dt = new DataTransfer();
  dt.items.add(new File([bytes], name));
  const target = document.querySelector(selector);
  const fire = (kind, on = target) => {
    const e = new DragEvent(kind, { dataTransfer: dt, bubbles: true, cancelable: true, composed: true });
    on.dispatchEvent(e);
    return e.defaultPrevented;
  };
  const lit = () => document.body.classList.contains("dragging") && document.getElementById("drop").classList.contains("over");
  const out = { enter: fire("dragenter"), over: fire("dragover"), litWhileOver: lit() };
  out.dropTaken = fire("drop");
  out.litAfterDrop = lit();
  return out;
}`;

// Drag over the page, then over a child of the drop box, then leave the page: the highlight must
// stay on while the pointer is over a child and go off only when the drag leaves the page.
const LEAVE_IN_PAGE = `(() => {
  const dt = new DataTransfer();
  dt.items.add(new File(["x"], "x.step"));
  const fire = (kind, on) => on.dispatchEvent(new DragEvent(kind, { dataTransfer: dt, bubbles: true, cancelable: true }));
  const lit = () => document.body.classList.contains("dragging");
  const label = document.querySelector("#drop label");
  fire("dragenter", document.body);
  fire("dragenter", label);
  fire("dragleave", document.body);
  const overChild = lit();
  fire("dragleave", label);
  return { overChild, afterLeave: lit() };
})()`;

// The rule ids of a test part, sorted, from data/machinability/expected.json.
function expectedRules(expected, part) {
  return Object.entries(expected.parts[part].rules)
    .flatMap(([rule, n]) => Array(n).fill(rule))
    .sort();
}

// The rule of each place shown, sorted: a card of a repeated problem (CamCraftLabs#263) counts once
// for each of its places. Run in the page.
const PLACES_IN_PAGE = `[...document.querySelectorAll("#findings > li")]
  .flatMap((li) => Array(Number(li.dataset.places) || 0).fill(li.querySelector(".rule")?.textContent))
  .sort()`;

function args(argv) {
  const out = { dir: null, chrome: process.env.CHROME_PATH ?? null, shot: null };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--chrome") out.chrome = argv[++i];
    else if (argv[i] === "--shot") out.shot = argv[++i];
    else out.dir = resolve(argv[i]);
  }
  assert.ok(out.dir, "usage: node smoke.mjs <build-dir> [--chrome <path>] [--shot <file.png>]");
  return out;
}

async function main() {
  const a = args(process.argv.slice(2));
  const chrome = findChrome(a.chrome);
  const { server, url } = await startServer(a.dir);
  let browser = null;
  let ws = null;
  const errors = [];
  // Minutes: the first design fetches and compiles the large design reader (CamCraftLabs#255).
  const watchdog = setTimeout(() => (console.error("smoke test timed out"), process.exit(1)), 420_000);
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
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }).catch(() => null);
      return r?.result?.value ?? null;
    };
    const status = () => evaluate(`document.getElementById("status")?.textContent ?? ""`);
    const until = async (test, what, ms = 60_000) => {
      for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(100)) {
        const s = await status();
        if (s && test(s)) return s;
      }
      throw new Error(`${what}: no result in ${ms / 1000} s (status: ${await status()})`);
    };

    await api.send("Page.navigate", { url });
    const ready = await until((s) => s.startsWith("Ready") || s.startsWith("The reader did not load"), "loading");
    assert.match(ready, /^Ready\. Drop a STEP file or a SolidCraft design, or choose one\.$/, "the reader loads and WebGL is on");

    await evaluate(`document.getElementById("example").click()`);
    const done = await until((s) => /^example\.step: /.test(s) || s.startsWith("Cannot check"), "the example part");
    // The 10 undercut findings; equal ones are one card (CamCraftLabs#263).
    const example = done.match(/^example\.step: (\d+) problems? in 10 places /);
    assert.ok(example, done);
    const page = await evaluate(`(() => {
      const c = document.getElementById("view");
      return {
        score: document.getElementById("score-value").textContent,
        setups: document.getElementById("setups").textContent,
        findings: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent),
        places: [...document.querySelectorAll("#findings > li")].reduce((n, li) => n + Number(li.dataset.places), 0),
        viewShown: !document.getElementById("workspace").hidden && !c.hidden,
        triangles: Number(c.dataset.triangles), glError: Number(c.dataset.glError),
      };
    })()`);
    assert.match(page.score, /^Score \d+ of 100$/);
    // The default tool directions are the top only (CamCraftLabs#261), named in plain words.
    assert.match(page.setups, /^1 setup: top\. /);
    const choice = await evaluate(`(() => {
      const d = document.getElementById("directions");
      const before = { value: d.value, rotaryHidden: document.getElementById("rotary-settings").hidden };
      d.value = "4axis";
      d.dispatchEvent(new Event("change"));
      const after = !document.getElementById("rotary-settings").hidden;
      d.value = "top";
      d.dispatchEvent(new Event("change"));
      return { ...before, rotaryShownFor4axis: after };
    })()`);
    assert.deepEqual(choice, { value: "top", rotaryHidden: true, rotaryShownFor4axis: true });
    assert.deepEqual(page.findings, Array(Number(example[1])).fill("MACH-UNDERCUT"));
    assert.equal(page.places, 10);
    assert.ok(page.viewShown && page.triangles > 100, `the 3D view drew the part: ${JSON.stringify(page)}`);
    assert.equal(page.glError, 0, "no WebGL error");

    // The finding card (CamCraftLabs#269): bold title and labels with normal text after them, a
    // close-up and a sketch as inline SVG, fixes with their trade-offs, then the sources, closed,
    // whose web addresses are links that open in a new tab.
    await sleep(300);
    const card = await evaluate(`(() => {
      const li = document.querySelector("#findings > li");
      const fixes = li.querySelector(".fix-list");
      const sources = li.querySelector("details.sources");
      const weight = (e) => Number(getComputedStyle(e).fontWeight);
      return {
        places: Number(li.dataset.places),
        placesBeforeSources: Boolean(li.querySelector(":scope > details.places")?.compareDocumentPosition(sources) & Node.DOCUMENT_POSITION_FOLLOWING),
        what: li.querySelector(".title")?.textContent ?? "",
        title: li.querySelector(".title strong")?.textContent ?? "",
        titleWeight: weight(li.querySelector(".title strong")),
        labels: [...li.querySelectorAll("p > strong, summary > strong")].map((s) => s.textContent),
        labelWeights: [...li.querySelectorAll("p > strong, summary > strong")].map(weight),
        textWeights: [...li.querySelectorAll("p.where, p.why, p.measure")].map(weight),
        trades: [...fixes.querySelectorAll("ul.fix > li > span.trade")].length,
        fixItems: fixes.querySelectorAll("ul.fix > li").length,
        sourcesAfterFixes: Boolean(fixes.compareDocumentPosition(sources) & Node.DOCUMENT_POSITION_FOLLOWING),
        lastIsSources: [...li.children].filter((c) => c.tagName !== "P" || !c.textContent.startsWith("This finding is about")).pop() === sources,
        open: sources.open,
        summary: sources.querySelector("summary").textContent,
        lines: sources.querySelectorAll("ol > li").length,
        links: [...sources.querySelectorAll("a[href]")].map((a) => ({ href: a.getAttribute("href"), target: a.target, rel: a.rel })),
        images: [...li.querySelectorAll(".pics > *")].map((i) => ({ cls: i.getAttribute("class"), svg: i.namespaceURI === "http://www.w3.org/2000/svg", width: i.getBoundingClientRect().width, shapes: i.querySelectorAll("rect, path, polygon, circle, text").length, unsafe: i.querySelectorAll("script, foreignObject, image, a, [href], [style]").length })),
      };
    })()`);
    assert.equal(card.title, "Face that the tool cannot reach");
    assert.ok(card.titleWeight >= 600, `bold title: ${JSON.stringify(card)}`);
    for (const l of ["Why it matters:", "Fix:", "Sources"]) assert.ok(card.labels.includes(l), `label ${l}: ${card.labels}`);
    // A card of one place has its Where; a problem in several places (CamCraftLabs#263) has no
    // single Where: its title says the count, and its places come before the sources.
    if (card.places === 1) assert.ok(card.labels.includes("Where:"), `label Where:: ${card.labels}`);
    else {
      assert.ok(!card.labels.includes("Where:"), `no single Where on a group: ${card.labels}`);
      assert.equal(card.what, `${card.title}: ${card.places} places`);
      assert.ok(card.placesBeforeSources, "the places come before the sources");
    }
    assert.ok(card.labelWeights.every((w) => w >= 600), `bold labels: ${card.labelWeights}`);
    assert.ok(card.textWeights.length > 0 && card.textWeights.every((w) => w < 600), `normal text: ${card.textWeights}`);
    assert.ok(card.fixItems > 0 && card.trades === card.fixItems, "each fix has its trade-off under it");
    assert.ok(card.sourcesAfterFixes && card.lastIsSources, "the sources come after the fixes, last");
    assert.equal(card.open, false, "the sources are closed by default");
    assert.equal(card.summary, `Sources (${card.lines})`);
    assert.ok(card.links.length > 0, "a source link");
    for (const a of card.links) {
      assert.match(a.href, /^https:\/\/[^\s,]+$/);
      assert.equal(a.target, "_blank");
      assert.match(a.rel, /\bnoopener\b/);
    }
    assert.deepEqual(card.images.map((i) => i.cls), ["closeup", "sketch"]);
    assert.ok(card.images.every((i) => i.svg && i.width > 0 && i.shapes > 1 && i.unsafe === 0), `the pictures are inline SVG: ${JSON.stringify(card.images)}`);

    // Clicking the close-up selects its finding in the 3D view.
    const viaPicture = await evaluate(`(() => {
      const lis = document.querySelectorAll("#findings > li");
      // Choose another card first; with one card (equal places are one card), drop the mark.
      (lis[1] ?? document.getElementById("clear")).click();
      const before = lis[0].classList.contains("chosen");
      lis[0].querySelector("svg.closeup").dispatchEvent(new MouseEvent("click", { bubbles: true }));
      const out = { before, after: lis[0].classList.contains("chosen"), selected: Number(document.getElementById("view").dataset.selected) };
      document.getElementById("clear").click();
      return out;
    })()`);
    assert.ok(!viaPicture.before && viaPicture.after && viaPicture.selected > 0, `the close-up selects: ${JSON.stringify(viaPicture)}`);

    // Choosing the finding marks its faces in the view.
    const selected = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.ok(selected > 0, "the finding marks faces in the view");
    // The list checks walk however many cards the grouping leaves (CamCraftLabs#263).
    assert.equal(await checkList(evaluate), Number(example[1]), "the list checks walked every card");
    const heights = await checkLayout(api, evaluate);

    // Drag and drop anywhere on the page (CamCraftLabs#260): two different parts, each dropped on
    // the page body and on the drop box; each drop replaces the result of the one before.
    const expected = JSON.parse(await readFile(join(DATA, "expected.json"), "utf8"));
    const partB64 = async (p) => (await readFile(join(DATA, "parts", `${p}.step`))).toString("base64");
    const shown = () =>
      evaluate(`({
        status: document.getElementById("status").textContent,
        rules: ${PLACES_IN_PAGE},
        scoreShown: !document.getElementById("score").hidden,
        again: !document.getElementById("again").disabled,
      })`);
    const drops = [];
    for (const [selector, part] of [
      ["body", "sharp_corner"],
      ["body", "deep_hole"],
      ["#drop", "sharp_corner"],
      ["#drop", "deep_hole"],
    ]) {
      const name = `${part}.step`;
      const step = await evaluate(`(${DROP_IN_PAGE})(${JSON.stringify(selector)}, ${JSON.stringify(name)}, ${JSON.stringify(await partB64(part))})`);
      const where = `drop of ${name} on ${selector}`;
      assert.deepEqual(step, { enter: true, over: true, litWhileOver: true, dropTaken: true, litAfterDrop: false }, `${where}: the page takes the drag and the drop`);
      const want = expectedRules(expected, part);
      const s = await until((x) => x.startsWith(`${name}: `) || x.startsWith("Cannot check"), where);
      assert.match(s, new RegExp(`^${name.replace(".", "\\.")}: \\d+ problems? in ${want.length} places? `), where);
      const r = await shown();
      assert.deepEqual(r.rules, want, `${where}: the findings of ${part}`);
      assert.ok(r.scoreShown && r.again, `${where}: score shown, "check again" on`);
      drops.push(`${selector} ${part}: ${want.length}`);
    }

    // The highlight stays on over a child of the drop box and goes off when the drag leaves.
    const leave = await evaluate(LEAVE_IN_PAGE);
    assert.deepEqual(leave, { overChild: true, afterLeave: false }, "the page highlight while a file is dragged");

    // SolidCraft designs dropped as they are (CamCraftLabs#255): smoke-designs.mjs.
    const scDrops = await checkDesigns({ evaluate, dropInPage: DROP_IN_PAGE, until, shown, rulesOf: (part) => expectedRules(expected, part) });

    // A dropped file that is not STEP gets a clear message and clears the old result.
    const txt = await evaluate(`(${DROP_IN_PAGE})("body", "notes.txt", ${JSON.stringify(Buffer.from("not a part").toString("base64"))})`);
    assert.equal(txt.dropTaken, true, "a non-STEP drop is taken, not opened by the browser");
    const notStep = await shown();
    assert.equal(notStep.status, "notes.txt is not a STEP file or a SolidCraft design. Drop a file that ends in .step, .stp, .sc or .solidcraft.");
    assert.deepEqual([notStep.rules, notStep.scoreShown, notStep.again], [[], false, false], "the old result is cleared");

    // "Choose File" with the same file twice checks it twice (the input is emptied after use).
    const { root } = await api.send("DOM.getDocument");
    const { nodeId } = await api.send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" });
    const chosen = join(DATA, "parts", "thin_wall.step");
    const wantWall = expectedRules(expected, "thin_wall");
    for (const round of [1, 2]) {
      await evaluate(`document.getElementById("status").textContent = "waiting for choose ${round}"`);
      await api.send("DOM.setFileInputFiles", { nodeId, files: [chosen] });
      await until((x) => x.startsWith("thin_wall.step: ") || x.startsWith("Cannot check"), `choose ${round}`);
      const r = await shown();
      assert.deepEqual(r.rules, wantWall, `choose ${round}: the findings of thin_wall`);
      assert.equal(await evaluate(`document.getElementById("file").value`), "", `choose ${round}: the input is emptied`);
    }

    // The envelope drawing (CamCraftLabs#278): a travel at which the part's longer side uses 90 %
    // of X and Y gives one tight bar in the costly colour and a MACH-NEAR-TRAVEL card.
    const sizes = (await evaluate(`document.getElementById("setups").textContent`)).match(/Part size ([\d.]+) x ([\d.]+) x ([\d.]+) mm/);
    assert.ok(sizes, "the part size is shown");
    const xy = Math.max(Number(sizes[1]), Number(sizes[2])) / 0.9;
    await evaluate(`document.getElementById("travel").value = "${xy}, ${xy}, 5000"; document.getElementById("status").textContent = "waiting for the envelope"`);
    await evaluate(`document.getElementById("again").click()`);
    await until((x) => x.startsWith("thin_wall.step: ") || x.startsWith("Cannot check"), "check again with a travel");
    const env = await evaluate(`(() => {
      const box = document.getElementById("envelope");
      return {
        shown: !box.hidden,
        rows: box.querySelectorAll("g.env-row").length,
        tight: [...box.querySelectorAll("g.env-row.tight")].map((g) => g.dataset.axis),
        costly: [...box.querySelectorAll("g.env-row.tight rect")].some((r) => r.getAttribute("fill") === "#e69f00"),
        card: [...document.querySelectorAll("#findings li .rule")].some((x) => x.textContent === "MACH-NEAR-TRAVEL"),
        boxTight: document.getElementById("view").dataset.boxTight,
        tightLabel: [...document.querySelectorAll(".box-label.tight")].map((x) => x.textContent),
      };
    })()`);
    assert.equal(env.shown && env.rows, 3, `the envelope has a bar per axis: ${JSON.stringify(env)}`);
    assert.equal(env.tight.length, 1, `one tight axis: ${JSON.stringify(env)}`);
    assert.ok(env.costly && env.card, `the tight axis is costly and has its finding: ${JSON.stringify(env)}`);
    // the Envelope box of the 3D view (CamCraftLabs#276) marks the same axis, its label with the share
    assert.equal(env.boxTight, env.tight.join(" "), `the 3D envelope box marks the tight axis: ${JSON.stringify(env)}`);
    assert.ok(env.tightLabel.length === 1 && / \(90%\)$/.test(env.tightLabel[0]), `tight label: ${JSON.stringify(env)}`);
    await evaluate(`document.getElementById("travel").value = ""`);

    // The slot plate (CamCraftLabs#263), chosen in the file input as a person would: its 72 sharp
    // corners are one card with a collapsed list of places; the card marks all their faces, one
    // place marks its two. The six sides, as in expected.json: from the top only (the default since
    // CamCraftLabs#261) the thin wall is not found.
    const pickDirections = (v) => evaluate(`(() => { const d = document.getElementById("directions"); d.value = ${JSON.stringify(v)}; d.dispatchEvent(new Event("change")); return d.value; })()`);
    assert.equal(await pickDirections("6"), "6");
    await api.send("DOM.setFileInputFiles", { nodeId, files: [join(DATA, "parts", "slot_plate.step")] });
    const plate = await until((s) => /^slot_plate\.step: /.test(s) || s.startsWith("Cannot check"), "the slot plate");
    assert.match(plate, /^slot_plate\.step: 2 problems in 73 places /);
    const cards = await evaluate(`[...document.querySelectorAll("#findings > li")].map((li) => ({
      rule: li.querySelector(".rule")?.textContent, places: Number(li.dataset.places),
      open: li.querySelector("details.places")?.open ?? null, items: li.querySelectorAll(".place").length,
    }))`);
    assert.deepEqual(cards, [
      { rule: "MACH-SHARP-CORNER", places: 72, open: false, items: 72 },
      { rule: "MACH-THIN-WALL", places: 1, open: null, items: 0 },
    ]);
    const groupFaces = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.equal(groupFaces, 72, "the card of the corners marks the walls of all 18 slots");
    const placeFaces = await evaluate(`(() => { document.querySelector("#findings .place").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.equal(placeFaces, 2, "one place marks the two faces of its corner");

    // A part with B-spline faces (CamCraftLabs#258), through the page's own file input: it is
    // read, scored and drawn, not refused.
    await api.send("DOM.setFileInputFiles", { nodeId, files: [join(DATA, "parts", "loft_boss.step")] });
    const bsDone = await until((s) => /^loft_boss\.step: /.test(s) || s.startsWith("Cannot check"), "the B-spline part");
    // expected.json is for the six sides (CamCraftLabs#261), still chosen from the slot plate above.
    const bsWant = expectedRules(expected, "loft_boss").length;
    assert.match(bsDone, bsWant === 0 ? /^loft_boss\.step: no findings / : new RegExp(`^loft_boss\\.step: \\d+ problems? in ${bsWant} places? `));
    const bs = await evaluate(`(() => {
      const c = document.getElementById("view");
      return {
        score: document.getElementById("score-value").textContent,
        setups: document.getElementById("setups").textContent,
        triangles: Number(c.dataset.triangles), glError: Number(c.dataset.glError),
      };
    })()`);
    assert.match(bs.score, /^Score \d+ of 100$/);
    assert.match(bs.setups, /Read \d+ faces \(.*\d+ other/, "the freeform faces are read");
    assert.ok(bs.triangles > 100, `the 3D view drew the B-spline part: ${JSON.stringify(bs)}`);
    assert.equal(bs.glError, 0, "no WebGL error on the B-spline part");
    assert.equal(await pickDirections("top"), "top");
    await checkScoreTable(api, evaluate, until, { nodeId, file: join(DATA, "parts", "odd_hole.step") });

    if (a.shot) {
      await evaluate(`document.getElementById("view").scrollIntoView()`);
      await sleep(300);
      const shot = await api.send("Page.captureScreenshot", { format: "png" });
      await writeFile(a.shot, Buffer.from(shot.data, "base64"));
    }
    // "Apply fix" (CamCraftLabs#264): a part with sharp inside corners through the file input,
    // then "Round all sharp inside corners": the check after it has no sharp corner left and
    // the changed STEP is offered for download.
    await api.send("DOM.setFileInputFiles", { nodeId, files: [join(DATA, "parts", "sharp_corner.step")] });
    await until((s) => /^sharp_corner\.step: /.test(s) || s.startsWith("Cannot check"), "the sharp-corner part");
    const offered = await evaluate(`(() => ({
      fixShown: !document.getElementById("fix").hidden,
      buttons: document.querySelectorAll("#findings .fixes button").length,
      cards: [...document.querySelectorAll("#findings > li")].map((li) => Number(li.dataset.places)),
    }))()`);
    // The 4 equal corners are one card (CamCraftLabs#263) whose button fixes all of them.
    assert.ok(offered.fixShown && offered.buttons >= 1, `Apply fix is offered: ${JSON.stringify(offered)}`);
    assert.deepEqual(offered.cards, [4], `the 4 corners are one card: ${JSON.stringify(offered)}`);
    await evaluate(`document.getElementById("fix-all").click()`);
    const fixed = await until((s) => /^sharp_corner-fixed\.step: /.test(s) || s.startsWith("Cannot apply"), "Apply fix");
    // The default radius is 1.3 x the 3 mm default tool radius (CamCraftLabs#261), shown as R3.9
    // and not as the raw float 3.9000000000000004.
    assert.match(fixed, /^sharp_corner-fixed\.step: 4 corners rounded with R3\.9; 4 findings gone, 0 left\.$/);
    const after = await evaluate(`(() => {
      const a = document.getElementById("fix-download");
      return {
        score: document.getElementById("score-value").textContent,
        shown: !document.getElementById("fix-result").hidden,
        href: a.getAttribute("href"), download: a.getAttribute("download"),
        gone: [...document.querySelectorAll("#fix-lines li.gone")].length,
      };
    })()`);
    assert.equal(after.score, "Score 100 of 100");
    assert.ok(after.shown && after.href.startsWith("blob:") && after.download === "sharp_corner-fixed.step", JSON.stringify(after));
    assert.equal(after.gone, 4);

    // The machine picker and the Envelope and Stock boxes (CamCraftLabs#276).
    const boxes = await checkBoxes(evaluate, until, "sharp_corner-fixed.step");

    assert.equal(errors.length, 0, `the console must stay clean:\n  ${errors.join("\n  ")}`);
    console.log(`browser: headless; ${done}; ${page.score}; ${page.setups.split(".")[0]}; view: ${page.triangles} triangles, ${selected} face(s) marked by the first finding`);
    console.log(`list: filters, Clear and up/down pass; view height ${heights.wide} px beside the list (1280x800), ${heights.narrow} px on top (390x800)`);
    console.log(`drops (target part: findings): ${drops.join("; ")}; not-STEP drop: message; same file chosen twice: checked twice`);
    console.log(`SolidCraft designs dropped: ${scDrops}`);
    console.log(`browser: headless; ${bsDone}; ${bs.score}; view: ${bs.triangles} triangles`);
    console.log(`browser: headless; ${plate}; the corner card marks ${groupFaces} faces, one place ${placeFaces}`);
    console.log(`Apply fix: ${fixed} ${after.score}; download ${after.download}`);
    console.log(`envelope: 3 bars, tight axis ${env.tight.join(", ")} in the costly colour, MACH-NEAR-TRAVEL card shown; 3D Envelope box: ${env.tightLabel[0]}`);
    console.log(boxes);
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
