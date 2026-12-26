// Tests of the end of the browser in chrome.mjs (CamCraftLabs#1375): no process and no profile of it stays
// when a test ends in any way, also when the browser is a start script with the real one below it. With a
// stand-in, and with real Chrome where there is one. Original code; Node 22+, no npm packages.

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { close, findChrome, launch, sleep } from "./chrome.mjs";

const HELPER = JSON.stringify(new URL("./chrome.mjs", import.meta.url).href);

async function folder(t, name) {
  const dir = await mkdtemp(join(tmpdir(), name));
  t.after(() => rm(dir, { recursive: true, force: true, maxRetries: 5 }));
  return dir;
}

// The processes with `dir` in their command line: those of the browser name its profile there.
const running = (dir) =>
  execFileSync("ps", ["-A", "-ww", "-o", "pid=,args="], { encoding: "utf8", maxBuffer: 1 << 26 })
    .split("\n")
    .filter((line) => line.includes(dir));

const profiles = (dir) => readdirSync(dir).filter((name) => name.startsWith("machinability-web-smoke-"));

// Nothing of the browser is left 5 seconds from now at the latest.
async function gone(dir) {
  for (const deadline = Date.now() + 5_000; Date.now() < deadline; await sleep(50)) {
    if (running(dir).length === 0 && profiles(dir).length === 0) break;
  }
  assert.deepEqual(running(dir), []);
  assert.deepEqual(profiles(dir), []);
}

// Runs `script` with its temporary files in a new folder and ends it with the signal `how` when the
// browser runs.
async function endInTheMiddle(t, script, args, how) {
  const dir = await folder(t, "chrome-end-");
  const child = spawn(process.execPath, [script, ...args], { env: { ...process.env, TMPDIR: dir }, stdio: "ignore" });
  const ended = new Promise((done) => child.once("exit", (code, signal) => done(signal ?? code)));
  const up = () => profiles(dir).some((p) => existsSync(join(dir, p, "DevToolsActivePort")));
  for (const deadline = Date.now() + 30_000; !up(); await sleep(20)) {
    assert.ok(Date.now() < deadline && child.exitCode === null, "the browser did not start");
  }
  assert.ok(running(dir).length >= 2, "the browser and its guard are found while they run");
  child.kill(how);
  assert.equal(await ended, how);
  await gone(dir);
}

// A browser that is a start script, as /usr/bin/brave-browser is: `line` runs the real one below it.
async function startScript(t, line) {
  const path = join(await folder(t, "start-script-"), "browser");
  await writeFile(path, `#!/bin/sh\n${line}\nexit $?\n`, { mode: 0o755 });
  return path;
}

// The stand-in below the script: a shell with the profile in its command line. It ignores the polite signals.
const STAND_IN = `for a in "$@"; do case "$a" in --user-data-dir=*) profile="\${a#--user-data-dir=}" ;; esac; done
sh -c 'trap "" TERM HUP INT; echo 4567 > "$0/DevToolsActivePort"; while :; do sleep 1; done' "$profile"`;

// A test program that starts the browser and then does `after`.
async function user(t, after) {
  const path = join(await folder(t, "chrome-user-"), "user.mjs");
  await writeFile(path, `import { launch } from ${HELPER};\nawait launch(process.argv[2]);\n${after}\n`);
  return path;
}

for (const how of ["SIGTERM", "SIGINT", "SIGHUP", "SIGKILL"]) {
  test(`a test ended by ${how} leaves no browser below a start script`, async (t) => {
    await endInTheMiddle(t, await user(t, "setInterval(() => {}, 1000);"), [await startScript(t, STAND_IN)], how);
  });
}

test("a test that exits or fails without close() leaves no browser below a start script", async (t) => {
  const browser = await startScript(t, STAND_IN);
  for (const after of ["process.exit(1);", 'throw new Error("a failure");']) {
    const dir = await folder(t, "chrome-end-");
    const program = await user(t, after);
    const child = spawn(process.execPath, [program, browser], { env: { ...process.env, TMPDIR: dir }, stdio: "ignore" });
    assert.equal(await new Promise((done) => child.once("exit", done)), 1);
    await gone(dir);
  }
});

test("close() waits until the browser below a start script and its profile are gone", async (t) => {
  const browser = await launch(await startScript(t, STAND_IN));
  assert.ok(running(browser.profile).length >= 2);
  await close(browser);
  assert.deepEqual(running(browser.profile), []);
  assert.ok(!existsSync(browser.profile));
});

let chrome = null;
try {
  chrome = findChrome(process.env.CHROME_PATH);
} catch (e) {
  if (process.env.CI) throw e; // the runner has Chrome: do not skip there
}

// The real smoke tests, on an empty page: they wait for its content until they are ended.
const SMOKE = { "machinability-web": "./smoke.mjs", "nclint-web": "../../nclint-web/web/smoke.mjs" };
for (const [name, script] of Object.entries(SMOKE)) {
  for (const below of ["", " below a start script"]) {
    test(`the smoke test of ${name}, ended in the middle, leaves no Chrome${below}`, { skip: !chrome && "no Chrome here" }, async (t) => {
      const page = await folder(t, "empty-page-");
      await writeFile(join(page, "index.html"), "<!doctype html><title>empty</title><p id=status></p>");
      await writeFile(join(page, "glue.js"), "export const load = async () => ({ controls: () => [] });");
      await writeFile(join(page, "nclint_web.wasm"), "");
      const browser = below ? await startScript(t, `"${chrome}" "$@"`) : chrome;
      await endInTheMiddle(t, fileURLToPath(new URL(script, import.meta.url)), [page, "--chrome", browser], "SIGTERM");
    });
  }
}
