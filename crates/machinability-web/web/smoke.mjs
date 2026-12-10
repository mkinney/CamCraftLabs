// Headless-browser smoke test of the built page (CamCraftLabs#97). Serves the build folder, opens
// the page in Google Chrome or Chromium (headless, WebGL in software), loads the example part and
// checks in a real browser: the score, the findings, the 3D view drew the whole mesh without a
// WebGL error, choosing a finding marks its faces, and the console stays clean (no errors, no CSP
// violations). Original design on the DevTools protocol (Google's public debugging interface),
// like crates/nclint-web/web/smoke.mjs, whose static server it uses. No npm packages: Node 22+.
// Usage: node crates/machinability-web/web/smoke.mjs <build-dir> [--chrome <path>] [--shot <file.png>]

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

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

// What the page shows now: the cards in view, the faces marked yellow and coloured by kind, the
// legend and the chosen card.
const STATE = `(() => {
  const c = document.getElementById("view");
  const cards = [...document.querySelectorAll("#findings > li.finding")];
  return {
    visible: cards.filter((li) => !li.hidden).length,
    selected: Number(c.dataset.selected),
    coloured: Number(c.dataset.coloured),
    kinds: (c.dataset.kinds ?? "").split(" ").filter(Boolean),
    chosen: cards.findIndex((li) => li.classList.contains("chosen")),
    legend: [...document.querySelectorAll("#legend button.kind")].map((b) => ({
      kind: b.dataset.kind, text: b.textContent, on: b.getAttribute("aria-pressed") === "true", disabled: b.disabled,
    })),
  };
})()`;
const click = (selector) => `document.querySelector(${JSON.stringify(selector)}).click()`;
const key = (k) =>
  `document.querySelector("#findings").dispatchEvent(new KeyboardEvent("keydown", { key: "${k}", bubbles: true }))`;

// The legend filters, the highlight with Clear, and the up/down keys (CamCraftLabs#268).
async function checkList(evaluate) {
  const state = () => evaluate(STATE);
  const s0 = await state();
  assert.equal(s0.chosen, 0, "the first finding is chosen");
  assert.ok(s0.coloured > 0, `the other findings keep their colours while one is chosen: ${JSON.stringify(s0)}`);
  // Choosing it again drops the mark; Clear drops it too.
  await evaluate(click("#findings > li"));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "choosing again drops the mark");
  await evaluate(click("#findings > li"));
  assert.ok((await state()).selected > 0);
  await evaluate(click("#clear"));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "Clear drops the mark");
  const all = await state();
  const total = all.visible;

  // Each legend entry has its count; an entry with no finding is greyed (disabled).
  let sum = 0;
  for (const e of all.legend) {
    const n = Number(/\((\d+)\)$/.exec(e.text)?.[1]);
    assert.ok(Number.isInteger(n), `legend entry with a count: ${e.text}`);
    assert.equal(e.disabled, n === 0, `${e.kind}: greyed when its count is 0`);
    assert.ok(e.on, `${e.kind} is on at the start`);
    sum += n;
    e.n = n;
  }
  assert.equal(sum, total, "the legend counts add up to the cards");
  const used = all.legend.filter((e) => e.n > 0);
  assert.ok(used.length > 0);

  // A kind toggled off hides its cards and its face colours; toggled on again, they come back.
  for (const e of used) {
    await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
    const off = await state();
    assert.equal(off.visible, total - e.n, `${e.kind} off hides its ${e.n} card(s)`);
    assert.equal(off.legend.find((x) => x.kind === e.kind).on, false);
    assert.ok(all.kinds.includes(e.kind), `${e.kind} colours faces while on: ${all.kinds}`);
    assert.ok(!off.kinds.includes(e.kind), `${e.kind} off drops its face colours: ${off.kinds}`);
    if (used.length === 1) assert.equal(off.coloured, 0, "no colour is left with the only kind off");
    else assert.ok(off.coloured <= all.coloured, `${e.kind} off: ${off.coloured} of ${all.coloured} faces coloured`);
    await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
    const on = await state();
    assert.deepEqual([on.visible, on.coloured, on.kinds], [total, all.coloured, all.kinds]);
  }
  // Every kind off: no card and no colour; "All" turns every kind back on.
  for (const e of used) await evaluate(click(`#legend button[data-kind="${e.kind}"]`));
  const none = await state();
  assert.deepEqual([none.visible, none.coloured], [0, 0], "every kind off");
  await evaluate(click("#all"));
  const back = await state();
  assert.deepEqual([back.visible, back.coloured], [total, all.coloured], "All shows every kind again");
  assert.ok(back.legend.every((e) => e.on));

  // A chosen card whose kind goes off loses its mark.
  await evaluate(click("#findings > li"));
  const kind0 = await evaluate(`document.querySelector("#findings > li").dataset.kind`);
  await evaluate(click(`#legend button[data-kind="${kind0}"]`));
  assert.deepEqual([(await state()).selected, (await state()).chosen], [0, -1], "a hidden card loses its mark");
  await evaluate(click("#all"));

  // Up and down move between the findings and update the view.
  await evaluate(key("ArrowDown"));
  const k1 = await state();
  assert.equal(k1.chosen, 0, "down from nothing chooses the first finding");
  assert.ok(k1.selected > 0);
  await evaluate(key("ArrowDown"));
  await evaluate(key("ArrowDown"));
  assert.equal((await state()).chosen, 2, "down moves on");
  await evaluate(key("ArrowUp"));
  const k2 = await state();
  assert.equal(k2.chosen, 1, "up moves back");
  assert.equal(await evaluate(`document.activeElement === document.querySelectorAll("#findings > li")[1]`), true, "focus follows");
  await evaluate(click("#clear"));
}

// The 3D view stays in the viewport while the findings list scrolls: on a wide screen beside the
// list, which scrolls on its own; on a phone at the top, smaller, with the list under it.
async function checkLayout(api, evaluate) {
  const at = (width, height) =>
    api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  // Brings the list into view, notes where the view is, then chooses the last finding (the list or
  // the page scrolls to it) and notes where both are.
  const LAST = `(() => {
    document.getElementById("workspace").scrollIntoView();
    const view = document.getElementById("view");
    const before = view.getBoundingClientRect();
    const list = document.getElementById("findings");
    const cards = list.querySelectorAll(":scope > li");
    cards[cards.length - 1].click();
    const v = view.getBoundingClientRect();
    const l = cards[cards.length - 1].getBoundingClientRect();
    return { view: [v.top, v.bottom, v.left, v.right], before: [before.top, before.bottom], last: [l.top, l.bottom, l.left],
      listScrolled: list.scrollTop, pageScrolled: scrollY, listScrolls: getComputedStyle(list).overflowY,
      selected: Number(view.dataset.selected), height: innerHeight, width: innerWidth };
  })()`;
  const inView = (r, s) => r.view[0] >= 0 && r.view[1] <= s.height && r.view[1] - r.view[0] > 100;

  await at(1280, 800);
  await sleep(300);
  const wide = await evaluate(LAST);
  assert.ok(inView(wide, wide), `wide: the view stays in the viewport: ${JSON.stringify(wide)}`);
  assert.equal(wide.listScrolls, "auto", "wide: the list scrolls on its own");
  assert.ok(wide.listScrolled > 0, `wide: the list scrolled to the last finding: ${JSON.stringify(wide)}`);
  assert.deepEqual(wide.view.slice(0, 2), wide.before, "wide: the view did not move while the list scrolled");
  assert.ok(wide.last[2] > wide.view[3], "wide: the list is beside the view");
  assert.ok(wide.last[0] >= 0 && wide.last[1] <= wide.height, "wide: the chosen finding is in view");
  assert.ok(wide.selected > 0, "wide: its faces are marked");

  await at(390, 800);
  await sleep(300);
  const narrow = await evaluate(LAST);
  assert.ok(inView(narrow, narrow), `narrow: the view sticks to the top: ${JSON.stringify(narrow)}`);
  assert.ok(narrow.pageScrolled > 0, "narrow: the page scrolled to the last finding");
  assert.ok(narrow.view[1] - narrow.view[0] < wide.view[1] - wide.view[0], "narrow: the view is smaller");
  assert.ok(narrow.last[1] > narrow.view[1] && narrow.last[1] <= narrow.height, `narrow: the chosen finding shows under the view: ${JSON.stringify(narrow)}`);
  assert.equal(narrow.listScrolls, "visible", "narrow: the page scrolls the list");
  await api.send("Emulation.clearDeviceMetricsOverride");
  await evaluate(click("#clear"));
  await sleep(200);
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
    assert.match(page.setups, /^1 setup \(from \+Z\)/);
    assert.deepEqual(page.findings, Array(10).fill("MACH-UNDERCUT"));
    assert.ok(page.viewShown && page.triangles > 100, `the 3D view drew the part: ${JSON.stringify(page)}`);
    assert.equal(page.glError, 0, "no WebGL error");

    // Choosing the finding marks its faces in the view.
    const selected = await evaluate(`(() => { document.querySelector("#findings li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.ok(selected > 0, "the finding marks faces in the view");
    await checkList(evaluate);
    await checkLayout(api, evaluate);

    if (a.shot) {
      await evaluate(`document.getElementById("view").scrollIntoView()`);
      await sleep(300);
      const shot = await api.send("Page.captureScreenshot", { format: "png" });
      await writeFile(a.shot, Buffer.from(shot.data, "base64"));
    }
    assert.equal(errors.length, 0, `the console must stay clean:\n  ${errors.join("\n  ")}`);
    console.log(`browser: headless; ${done}; ${page.score}; ${page.setups.split(".")[0]}; view: ${page.triangles} triangles, ${selected} face(s) marked by the first finding`);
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
