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
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
// The slot plate test part (CamCraftLabs#263), given to the page's file input.
const SLOT_PLATE = join(dirname(fileURLToPath(import.meta.url)), "../../../data/machinability/parts/slot_plate.step");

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
    // The 10 undercut findings; equal ones are one card (CamCraftLabs#263).
    const shown = done.match(/^example\.step: (\d+) problems? in 10 places /);
    assert.ok(shown, done);
    const page = await evaluate(`(() => {
      const c = document.getElementById("view");
      return {
        score: document.getElementById("score-value").textContent,
        setups: document.getElementById("setups").textContent,
        findings: [...document.querySelectorAll("#findings > li")].map((li) => li.querySelector(".rule")?.textContent),
        places: [...document.querySelectorAll("#findings > li")].reduce((n, li) => n + Number(li.dataset.places), 0),
        viewShown: !document.getElementById("view-section").hidden,
        triangles: Number(c.dataset.triangles), glError: Number(c.dataset.glError),
      };
    })()`);
    assert.match(page.score, /^Score \d+ of 100$/);
    assert.match(page.setups, /^1 setup \(from \+Z\)/);
    assert.deepEqual(page.findings, Array(Number(shown[1])).fill("MACH-UNDERCUT"));
    assert.equal(page.places, 10);
    assert.ok(page.viewShown && page.triangles > 100, `the 3D view drew the part: ${JSON.stringify(page)}`);
    assert.equal(page.glError, 0, "no WebGL error");

    // Choosing the finding marks its faces in the view.
    const selected = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.ok(selected > 0, "the finding marks faces in the view");

    // The slot plate (CamCraftLabs#263), chosen in the file input as a person would: its 72 sharp
    // corners are one card with a collapsed list of places; the card marks all their faces, one
    // place marks its two.
    const doc = await api.send("DOM.getDocument", {});
    const input = await api.send("DOM.querySelector", { nodeId: doc.root.nodeId, selector: "#file" });
    await api.send("DOM.setFileInputFiles", { nodeId: input.nodeId, files: [SLOT_PLATE] });
    const plate = await until((s) => /^slot_plate\.step: /.test(s) || s.startsWith("Cannot check"), "the slot plate");
    assert.match(plate, /^slot_plate\.step: 2 problems in 73 places /);
    const cards = await evaluate(`[...document.querySelectorAll("#findings > li")].map((li) => ({
      rule: li.querySelector(".rule")?.textContent, places: Number(li.dataset.places),
      open: li.querySelector("details")?.open ?? null, items: li.querySelectorAll("li.place").length,
    }))`);
    assert.deepEqual(cards, [
      { rule: "MACH-SHARP-CORNER", places: 72, open: false, items: 72 },
      { rule: "MACH-THIN-WALL", places: 1, open: null, items: 0 },
    ]);
    const groupFaces = await evaluate(`(() => { document.querySelector("#findings > li").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.equal(groupFaces, 72, "the card of the corners marks the walls of all 18 slots");
    const placeFaces = await evaluate(`(() => { document.querySelector("#findings li.place").click(); return Number(document.getElementById("view").dataset.selected); })()`);
    assert.equal(placeFaces, 2, "one place marks the two faces of its corner");

    if (a.shot) {
      await evaluate(`document.getElementById("view").scrollIntoView()`);
      await sleep(300);
      const shot = await api.send("Page.captureScreenshot", { format: "png" });
      await writeFile(a.shot, Buffer.from(shot.data, "base64"));
    }
    assert.equal(errors.length, 0, `the console must stay clean:\n  ${errors.join("\n  ")}`);
    console.log(`browser: headless; ${done}; ${page.score}; ${page.setups.split(".")[0]}; view: ${page.triangles} triangles, ${selected} face(s) marked by the first finding`);
    console.log(`browser: headless; ${plate}; the corner card marks ${groupFaces} faces, one place ${placeFaces}`);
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
