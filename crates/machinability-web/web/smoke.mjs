// Headless-browser smoke test of the built page (CamCraftLabs#97). Serves the build folder, opens
// the page in Google Chrome or Chromium (headless, WebGL in software), loads the example part and
// checks in a real browser: the score, the findings, the 3D view drew the whole mesh without a
// WebGL error, the finding card (bold labels, pictures, fixes, then the sources with links),
// choosing a finding or its close-up marks its faces, and the console stays clean (no errors, no
// CSP violations). Original design on the DevTools protocol (Google's public debugging interface),
// like crates/nclint-web/web/smoke.mjs, whose static server it uses. No npm packages: Node 22+.
// Usage: node crates/machinability-web/web/smoke.mjs <build-dir> [--chrome <path>] [--shot <file.png>]

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { checkBoxes } from "./smoke-boxes.mjs";
import { checkLayout, checkList } from "./smoke-list.mjs";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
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

function findChrome(given) {
  const candidates = given
    ? [given]
    : process.platform === "darwin"
      ? ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Chromium.app/Contents/MacOS/Chromium"]
      : ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"];
  const found = candidates.find((c) => spawnSync(c, ["--version"], { stdio: "ignore", timeout: 10_000 }).status === 0);
  assert.ok(found, `no Chrome or Chromium found (tried: ${candidates.join(", ")}); pass --chrome <path>`);
  return found;
}

async function launch(chrome) {
  const profile = await mkdtemp(join(tmpdir(), "machinability-web-smoke-"));
  const child = spawn(
    chrome,
    [
      "--headless",
      "--remote-debugging-port=0",
      `--user-data-dir=${profile}`,
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-dev-shm-usage",
      "--use-angle=swiftshader",
      "--enable-unsafe-swiftshader",
      "--window-size=1200,2400",
      "about:blank",
    ],
    { stdio: "ignore" },
  );
  for (const deadline = Date.now() + 20_000; Date.now() < deadline; await sleep(100)) {
    const text = await readFile(join(profile, "DevToolsActivePort"), "utf8").catch(() => "");
    const port = Number.parseInt(text.split("\n")[0], 10);
    if (port > 0) return { child, port, profile };
    if (child.exitCode !== null) break;
  }
  child.kill("SIGKILL");
  throw new Error("Chrome did not open its DevTools port");
}

function client(ws) {
  let id = 0;
  const pending = new Map();
  const handlers = [];
  ws.addEventListener("message", (e) => {
    const m = JSON.parse(e.data);
    if (m.id !== undefined && pending.has(m.id)) {
      const { ok, fail } = pending.get(m.id);
      pending.delete(m.id);
      if (m.error) fail(new Error(m.error.message));
      else ok(m.result);
    } else handlers.forEach((h) => h(m));
  });
  return {
    send: (method, params = {}) =>
      new Promise((ok, fail) => {
        id += 1;
        pending.set(id, { ok, fail });
        ws.send(JSON.stringify({ id, method, params }));
      }),
    on: (h) => handlers.push(h),
  };
}

async function main() {
  const a = args(process.argv.slice(2));
  const chrome = findChrome(a.chrome);
  const { server, url } = await startServer(a.dir);
  let browser = null;
  let ws = null;
  const errors = [];
  const watchdog = setTimeout(() => {
    console.error("smoke test timed out");
    process.exit(1);
  }, 150_000);
  try {
    browser = await launch(chrome);
    const targets = await (await fetch(`http://127.0.0.1:${browser.port}/json/list`)).json();
    const target = targets.find((t) => t.type === "page");
    assert.ok(target, "no page target");
    ws = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((ok, fail) => {
      ws.addEventListener("open", ok, { once: true });
      ws.addEventListener("error", () => fail(new Error("DevTools socket")), { once: true });
    });
    const api = client(ws);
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
    const until = async (test, what) => {
      for (const deadline = Date.now() + 60_000; Date.now() < deadline; await sleep(100)) {
        const s = await status();
        if (s && test(s)) return s;
      }
      throw new Error(`${what}: no result in 60 s (status: ${await status()})`);
    };

    await api.send("Page.navigate", { url });
    const ready = await until((s) => s.startsWith("Ready") || s.startsWith("The reader did not load"), "loading");
    assert.match(ready, /^Ready\. Drop a STEP file or choose one\.$/, "the reader loads and WebGL is on");

    await evaluate(`document.getElementById("example").click()`);
    const done = await until((s) => /^example\.step: /.test(s) || s.startsWith("Cannot check"), "the example part");
    assert.match(done, /^example\.step: 10 findings /);
    const page = await evaluate(`(() => {
      const c = document.getElementById("view");
      return {
        score: document.getElementById("score-value").textContent,
        setups: document.getElementById("setups").textContent,
        findings: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent),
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
    assert.deepEqual(page.findings, Array(10).fill("MACH-UNDERCUT"));
    assert.ok(page.viewShown && page.triangles > 100, `the 3D view drew the part: ${JSON.stringify(page)}`);
    assert.equal(page.glError, 0, "no WebGL error");

    // The finding card (CamCraftLabs#269): bold title and labels with normal text after them, a
    // close-up and a sketch as images, fixes with their trade-offs, then the sources, closed,
    // whose web addresses are links that open in a new tab.
    await sleep(300);
    const card = await evaluate(`(() => {
      const li = document.querySelector("#findings > li");
      const fixes = li.querySelector(".fix-list");
      const sources = li.querySelector("details.sources");
      const weight = (e) => Number(getComputedStyle(e).fontWeight);
      return {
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
        images: [...li.querySelectorAll(".pics img")].map((i) => ({ cls: i.className, data: i.getAttribute("src").startsWith("data:image/svg+xml"), width: i.naturalWidth })),
      };
    })()`);
    assert.equal(card.title, "Face that the tool cannot reach");
    assert.ok(card.titleWeight >= 600, `bold title: ${JSON.stringify(card)}`);
    for (const l of ["Where:", "Why it matters:", "Fix:", "Sources"]) assert.ok(card.labels.includes(l), `label ${l}: ${card.labels}`);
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
    assert.ok(card.images.every((i) => i.data && i.width > 0), `the pictures load inline: ${JSON.stringify(card.images)}`);

    // Clicking the close-up selects its finding in the 3D view.
    const viaPicture = await evaluate(`(() => {
      const lis = document.querySelectorAll("#findings > li");
      lis[1].click();
      const before = lis[0].classList.contains("chosen");
      lis[0].querySelector("img.closeup").click();
      const out = { before, after: lis[0].classList.contains("chosen"), selected: Number(document.getElementById("view").dataset.selected) };
      document.getElementById("clear").click();
      return out;
    })()`);
    assert.ok(!viaPicture.before && viaPicture.after && viaPicture.selected > 0, `the close-up selects: ${JSON.stringify(viaPicture)}`);

    // Choosing the finding marks its faces in the view.
    const selected = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.ok(selected > 0, "the finding marks faces in the view");
    await checkList(evaluate);
    const heights = await checkLayout(api, evaluate);

    // Drag and drop anywhere on the page (CamCraftLabs#260): two different parts, each dropped on
    // the page body and on the drop box; each drop replaces the result of the one before.
    const expected = JSON.parse(await readFile(join(DATA, "expected.json"), "utf8"));
    const partB64 = async (p) => (await readFile(join(DATA, "parts", `${p}.step`))).toString("base64");
    const shown = () =>
      evaluate(`({
        status: document.getElementById("status").textContent,
        rules: [...document.querySelectorAll("#findings li .rule")].map((x) => x.textContent).sort(),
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
      assert.match(s, new RegExp(`^${name.replace(".", "\\.")}: ${want.length} findings? `), where);
      const r = await shown();
      assert.deepEqual(r.rules, want, `${where}: the findings of ${part}`);
      assert.ok(r.scoreShown && r.again, `${where}: score shown, "check again" on`);
      drops.push(`${selector} ${part}: ${want.length}`);
    }

    // The highlight stays on over a child of the drop box and goes off when the drag leaves.
    const leave = await evaluate(LEAVE_IN_PAGE);
    assert.deepEqual(leave, { overChild: true, afterLeave: false }, "the page highlight while a file is dragged");

    // A dropped file that is not STEP gets a clear message and clears the old result.
    const txt = await evaluate(`(${DROP_IN_PAGE})("body", "notes.txt", ${JSON.stringify(Buffer.from("not a part").toString("base64"))})`);
    assert.equal(txt.dropTaken, true, "a non-STEP drop is taken, not opened by the browser");
    const notStep = await shown();
    assert.equal(notStep.status, "notes.txt is not a STEP file. Drop a file that ends in .step or .stp.");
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
    }))()`);
    assert.ok(offered.fixShown && offered.buttons >= 4, `Apply fix is offered: ${JSON.stringify(offered)}`);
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
    console.log(`Apply fix: ${fixed} ${after.score}; download ${after.download}`);
    console.log(`envelope: 3 bars, tight axis ${env.tight.join(", ")} in the costly colour, MACH-NEAR-TRAVEL card shown; 3D Envelope box: ${env.tightLabel[0]}`);
    console.log(boxes);
    console.log("smoke test passed");
  } finally {
    clearTimeout(watchdog);
    ws?.close();
    if (browser) {
      const exited = new Promise((done) => browser.child.once("exit", done));
      browser.child.kill("SIGKILL");
      await exited;
      await rm(browser.profile, { recursive: true, force: true, maxRetries: 5 }).catch(() => {});
    }
    server.close();
    server.closeAllConnections();
  }
}

main().catch((e) => {
  console.error(`smoke test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
