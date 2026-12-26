// Headless Chrome for the browser tests of machinability web (smoke.mjs, theme.mjs): find the
// browser, start it with a fresh profile, and talk to one page over the DevTools protocol
// (Google's public debugging interface). Original code; no npm packages: Node 22+.
// The browser runs under a guard (`guarded`): this file, started as a program of its own. No browser stays
// when the test ends in any way, a SIGKILL too (CamCraftLabs#1375).

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const SELF = fileURLToPath(import.meta.url);

// Starts `command` in a process group of its own, under a guard process that holds the other end of a
// pipe to this test. The guard ends the whole group and removes the folder `trash` when the pipe closes
// (stop(), or the end of this process, however it comes) and when the command ends by itself. So a start
// script with the browser below it is ended too. Returns the guard; its exit means that all of that is done.
export function guarded(command, { trash = "", output = "ignore" } = {}) {
  const guard = spawn(process.execPath, [SELF, "--guard", trash, ...command], { detached: true, stdio: ["pipe", output, output] });
  guard.stdin.on("error", () => {}); // the guard ended first
  return guard;
}

// Ends what guarded() started, and waits until it is gone.
export async function stop(guard) {
  if (guard.exitCode !== null || guard.signalCode !== null) return;
  const exited = new Promise((done) => guard.once("exit", done));
  guard.stdin.end();
  await exited;
}

// The guard process. It is in a session of its own, so the signals of a terminal or to the group of the
// test do not reach it.
function runGuard(trash, [command, ...args]) {
  const child = spawn(command, args, { detached: true, stdio: ["ignore", "inherit", "inherit"] });
  let ending = false;
  const end = async (code) => {
    if (ending) return;
    ending = true;
    // Signal 0 only asks. It fails when the group is empty; a process that nobody collects may stay in it.
    const group = (signal) => {
      try {
        process.kill(-child.pid, signal);
        return true;
      } catch {
        return false;
      }
    };
    if (child.pid) {
      group("SIGKILL");
      for (const deadline = Date.now() + 2_000; group(0) && Date.now() < deadline; ) await sleep(20);
    }
    if (trash) await rm(trash, { recursive: true, force: true, maxRetries: 5 }).catch(() => {});
    process.exit(code);
  };
  child.once("error", (e) => {
    console.error(`cannot start ${command}: ${e.message}`);
    end(127);
  });
  child.once("exit", (code) => end(code ?? 1));
  for (const signal of ["SIGTERM", "SIGINT", "SIGHUP"]) process.on(signal, () => end(1));
  process.stdin.on("error", () => end(0)).on("close", () => end(0)).on("end", () => end(0)).resume();
}

export function findChrome(given) {
  const candidates = given
    ? [given]
    : process.platform === "darwin"
      ? ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Chromium.app/Contents/MacOS/Chromium"]
      : ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"];
  const found = candidates.find((c) => spawnSync(c, ["--version"], { stdio: "ignore", timeout: 10_000 }).status === 0);
  assert.ok(found, `no Chrome or Chromium found (tried: ${candidates.join(", ")}); pass --chrome <path>`);
  return found;
}

// `keep`: a profile folder to use and keep (its disk cache too), for a test that spans two browser
// runs (live-test.mjs, CamCraftLabs#329). Default: a fresh folder that close() removes.
// A browser that does not open its DevTools port in `wait` ms is stopped and started once more: on a
// CI runner the first start sometimes hangs. The second failure is an error.
export async function launch(chrome, keep = null, wait = 20_000) {
  const browser = (await start(chrome, keep, wait)) ?? (await start(chrome, keep, wait));
  if (!browser) throw new Error("Chrome did not open its DevTools port (2 starts)");
  return browser;
}

// One start of the browser; null when it did not open its DevTools port in `wait` ms.
async function start(chrome, keep, wait) {
  const profile = keep ?? (await mkdtemp(join(tmpdir(), "machinability-web-smoke-")));
  if (keep) {
    await mkdir(keep, { recursive: true });
    await rm(join(keep, "DevToolsActivePort"), { force: true }); // the port of the last run is stale
  }
  const child = guarded(
    [
      chrome,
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
    { trash: keep ? "" : profile },
  );
  for (const deadline = Date.now() + wait; Date.now() < deadline; await sleep(100)) {
    const text = await readFile(join(profile, "DevToolsActivePort"), "utf8").catch(() => "");
    const port = Number.parseInt(text.split("\n")[0], 10);
    if (port > 0) return { child, port, profile, keep: Boolean(keep) };
    if (child.exitCode !== null || child.signalCode !== null) break;
  }
  await stop(child);
  return null;
}

export function client(ws) {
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

// Opens the DevTools socket of the first page of `browser`; returns {ws, api}.
export async function connect(browser) {
  const targets = await (await fetch(`http://127.0.0.1:${browser.port}/json/list`)).json();
  const target = targets.find((t) => t.type === "page");
  assert.ok(target, "no page target");
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, fail) => {
    ws.addEventListener("open", ok, { once: true });
    ws.addEventListener("error", () => fail(new Error("DevTools socket")), { once: true });
  });
  return { ws, api: client(ws) };
}

// Stops the browser; its guard removes the profile. A kept profile is closed the normal way (Browser.close),
// so that Chrome writes its disk cache out, and is not removed.
export async function close(browser) {
  if (browser.keep) {
    const exited = new Promise((done) => browser.child.once("exit", done));
    try {
      const version = await (await fetch(`http://127.0.0.1:${browser.port}/json/version`)).json();
      const ws = new WebSocket(version.webSocketDebuggerUrl);
      await new Promise((ok, fail) => {
        ws.addEventListener("open", ok, { once: true });
        ws.addEventListener("error", () => fail(new Error("DevTools socket")), { once: true });
      });
      ws.send(JSON.stringify({ id: 1, method: "Browser.close" }));
      await Promise.race([exited, sleep(10_000)]);
    } catch {
      // fall through to the kill below
    }
  }
  await stop(browser.child);
}

if (process.argv[2] === "--guard" && process.argv[1] === SELF) runGuard(process.argv[3], process.argv.slice(4));
