// Headless-browser smoke test of the built page (CamCraftLabs#27; item 3 of CamCraftLabs#96).
// Serves the build folder, opens the page in the system's Google Chrome or Chromium in headless
// mode, drives it over the DevTools protocol, and checks in a real browser what the manual
// browser check recorded: the picker lists every built-in rule set, the seeded program shows its
// two findings with document and page, every control lints the program, and the console stays
// clean (no errors, no CSP violations). Original design; the DevTools protocol is Google's public
// debugging interface. No npm packages: Node 22 or later, for its built-in WebSocket (the same
// promise as test.mjs). Usage: node crates/nclint-web/web/smoke.mjs <build-dir> [--chrome <path>]
// The browser: --chrome, else CHROME_PATH, else a few well-known installs. The CI runner has Chrome.

import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { startServer } from "./smoke-server.mjs";
import { checkSize } from "./smoke-size.mjs";
import { checkTaper } from "./smoke-taper.mjs";

const POLL_MS = 100;
const READY_MS = 30_000;
const LIMIT_MS = 150_000;

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

function parseArgs(argv) {
  const rest = [];
  let chrome = null;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === "--chrome") {
      chrome = argv[i + 1];
      assert.ok(chrome, "--chrome needs a path");
      i += 1;
    } else {
      rest.push(argv[i]);
    }
  }
  assert.ok(rest[0], "usage: node smoke.mjs <build-dir> [--chrome <path>]");
  return { dir: resolve(rest[0]), chrome };
}

function findChrome(flag) {
  const candidates = [];
  if (flag) candidates.push(flag);
  if (process.env.CHROME_PATH) candidates.push(process.env.CHROME_PATH);
  if (process.platform === "darwin") {
    candidates.push(
      "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
      "/Applications/Chromium.app/Contents/MacOS/Chromium",
    );
  } else {
    candidates.push("google-chrome", "google-chrome-stable", "chromium", "chromium-browser");
  }
  for (const candidate of candidates) {
    const probe = spawnSync(candidate, ["--version"], { stdio: "ignore", timeout: 10_000 });
    if (probe.status === 0) return candidate;
  }
  assert.fail(
    `no Google Chrome or Chromium found (tried: ${candidates.join(", ")}); ` +
      "pass --chrome <path> or set CHROME_PATH",
  );
}

function launchChrome(chrome) {
  return (async () => {
    const userDataDir = await mkdtemp(join(tmpdir(), "nclint-web-smoke-"));
    const child = spawn(
      chrome,
      [
        "--headless",
        "--remote-debugging-port=0",
        `--user-data-dir=${userDataDir}`,
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-dev-shm-usage",
        "--disable-gpu",
        "about:blank",
      ],
      { stdio: "ignore" },
    );
    const portFile = join(userDataDir, "DevToolsActivePort");
    const deadline = Date.now() + 20_000;
    for (;;) {
      const text = await readFile(portFile, "utf8").catch(() => null);
      const port = Number.parseInt(text?.split("\n")[0] ?? "", 10);
      if (Number.isInteger(port) && port > 0) return { child, port, userDataDir };
      if (child.exitCode !== null) {
        await rm(userDataDir, { recursive: true, force: true });
        throw new Error(`Chrome exited early with code ${child.exitCode}`);
      }
      if (Date.now() > deadline) {
        child.kill("SIGKILL");
        await rm(userDataDir, { recursive: true, force: true });
        throw new Error("Chrome did not open its DevTools port in 20 s");
      }
      await sleep(POLL_MS);
    }
  })();
}

// The little DevTools-protocol client the test needs: send a command, get its result, take events.
function cdp(ws) {
  let nextId = 0;
  const pending = new Map();
  const handlers = [];
  ws.addEventListener("message", (event) => {
    const message = JSON.parse(event.data);
    if (message.id !== undefined && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(message.error.message));
      else resolve(message.result);
    } else {
      for (const handler of handlers) handler(message);
    }
  });
  return {
    send(method, params = {}) {
      nextId += 1;
      const id = nextId;
      ws.send(JSON.stringify({ id, method, params }));
      return new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
    },
    onEvent(handler) {
      handlers.push(handler);
    },
  };
}

async function openSocket(wsUrl) {
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", () => reject(new Error("could not open the DevTools socket")), {
      once: true,
    });
  });
  return ws;
}

const STATE = `(() => {
  const s = document.getElementById("status");
  return { status: s ? s.textContent : "", options: document.querySelectorAll("#control option").length };
})()`;
const DONE = /^(No findings for |\d+ findings? for )/;

async function main() {
  const { dir, chrome: chromeFlag } = parseArgs(process.argv.slice(2));
  const chrome = findChrome(chromeFlag);
  // The list the picker must equal: the engine's own built-in rule sets, through the same glue
  // the page uses (the Rust test of CamCraftLabs#96 item 2 derives the same list).
  const { load } = await import(pathToFileURL(join(dir, "glue.js")).href);
  const linter = await load(await readFile(join(dir, "nclint_web.wasm")));
  const expected = linter.controls();

  const { server, url } = await startServer(dir);
  let child = null;
  let userDataDir = null;
  let ws = null;
  const errors = [];
  const warnings = [];
  // One cleanup for every ending of the test: close the DevTools socket (an open socket would
  // keep the process alive), wait for Chrome to exit, then remove the browser profile, so rm
  // cannot race the browser's own writes (the review of PR #131 found ENOTEMPTY and hangs).
  let cleanedUp = false;
  const cleanup = async () => {
    if (cleanedUp) return;
    cleanedUp = true;
    clearTimeout(watchdog);
    if (ws) ws.close();
    if (child && child.exitCode === null && child.signalCode === null) {
      const exited = new Promise((done) => child.once("exit", done));
      child.kill("SIGKILL");
      await exited;
    }
    server.close();
    server.closeAllConnections();
    if (userDataDir) {
      await rm(userDataDir, { recursive: true, force: true, maxRetries: 5 }).catch((e) =>
        console.error(`could not remove the browser profile: ${e.message}`),
      );
    }
  };
  const watchdog = setTimeout(() => {
    console.error(`smoke test timed out after ${LIMIT_MS / 1000} s`);
    // Clean up before exiting, but bound the wait so a stuck browser cannot hang the exit too.
    Promise.race([cleanup(), sleep(5_000)]).finally(() => process.exit(1));
  }, LIMIT_MS);
  try {
    const launched = await launchChrome(chrome);
    child = launched.child;
    userDataDir = launched.userDataDir;
    let target = null;
    const targetDeadline = Date.now() + 10_000;
    while (!target && Date.now() < targetDeadline) {
      const targets = await fetch(`http://127.0.0.1:${launched.port}/json/list`)
        .then((r) => r.json())
        .catch(() => []);
      target = targets.find((t) => t.type === "page") ?? null;
      if (!target) await sleep(POLL_MS);
    }
    assert.ok(target, "Chrome exposed no page target");
    ws = await openSocket(target.webSocketDebuggerUrl);
    const api = cdp(ws);
    api.onEvent((message) => {
      if (message.method === "Runtime.exceptionThrown") {
        const d = message.params.exceptionDetails;
        errors.push(`uncaught: ${d.exception?.description ?? d.text}`);
      } else if (message.method === "Runtime.consoleAPICalled") {
        const text = message.params.args.map((a) => a.value ?? a.description ?? a.type).join(" ");
        if (message.params.type === "error") errors.push(`console.error: ${text}`);
        if (message.params.type === "warning") warnings.push(`console.warning: ${text}`);
      } else if (message.method === "Log.entryAdded") {
        const entry = message.params.entry;
        if (entry.level === "error") errors.push(`${entry.source}: ${entry.text}`);
        else if (entry.level === "warning") warnings.push(`${entry.source}: ${entry.text}`);
      }
    });
    await api.send("Runtime.enable");
    await api.send("Log.enable");
    // During a navigation the old context can vanish; the polling loops below tolerate that.
    const evaluate = async (expression, tolerate = false) => {
      try {
        const r = await api.send("Runtime.evaluate", {
          expression,
          returnByValue: true,
          awaitPromise: true,
        });
        if (r.exceptionDetails) {
          throw new Error(
            `the page script failed: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`,
          );
        }
        return r.result.value;
      } catch (e) {
        if (tolerate) return null;
        throw e;
      }
    };

    await api.send("Page.navigate", { url });
    // Wait for the app: the picker is filled when the WebAssembly module is ready.
    const readyDeadline = Date.now() + READY_MS;
    let s = null;
    for (;;) {
      s = await evaluate(STATE, true);
      if (s) {
        if (s.status.startsWith("The checker did not load")) throw new Error(s.status);
        if (s.options > 0) break;
      }
      if (Date.now() > readyDeadline) {
        throw new Error(
          `the page did not become ready in ${READY_MS / 1000} s (status: ${s?.status})`,
        );
      }
      await sleep(POLL_MS);
    }

    // 1. The picker lists every built-in rule set, in the engine's order (by maker, then title:
    // CamCraftLabs#520), with its title, under the <optgroup> of its maker.
    const picker = await evaluate(
      `[...document.querySelectorAll("#control option")].map((o) => ({ id: o.value, title: o.textContent, maker: o.parentElement.label }))`,
    );
    assert.deepEqual(
      picker,
      expected,
      "the picker must list every built-in rule set as the engine does",
    );
    const head = await evaluate(
      `({ value: document.getElementById("control").value, count: document.getElementById("count").textContent })`,
    );
    assert.equal(head.value, "fanuc-0if-mc", "the picker starts on the default control");
    assert.equal(head.count, `${expected.length} controls`, "the page shows the number of controls");

    // 2. "Load a program with seeded faults" with Fanuc 0i-F: the two expected findings, cited.
    await evaluate(`document.getElementById("example").click()`);
    const resultDeadline = Date.now() + READY_MS;
    let status = "";
    for (;;) {
      status = (await evaluate(STATE, true))?.status ?? "";
      if (DONE.test(status)) break;
      if (Date.now() > resultDeadline) {
        throw new Error(
          `the seeded program gave no result in ${READY_MS / 1000} s (status: ${status})`,
        );
      }
      await sleep(POLL_MS);
    }
    assert.match(
      status,
      /^2 findings for /,
      `the seeded program must give exactly two findings (status: ${status})`,
    );
    const findings = await evaluate(
      `[...document.querySelectorAll("#findings li")].map((li) => ({
        line: li.querySelector(".line")?.textContent ?? null,
        rule: li.querySelector(".rule")?.textContent ?? null,
        cite: li.querySelector(".cite")?.textContent ?? "",
        href: li.querySelector(".cite a")?.href ?? "",
        fact: li.querySelector(".fact")?.textContent ?? "",
      }))`,
    );
    assert.equal(findings.length, 2, "two findings on the page");
    assert.equal(findings[0].line, "Line 5");
    assert.equal(findings[0].rule, "FANUC-0IF-MC-01");
    assert.equal(findings[1].line, "Line 6");
    assert.equal(findings[1].rule, "FANUC-0IF-MC-06");
    for (const f of findings) {
      const cited = /Source: (.+), page (\d+)\./.exec(f.cite);
      assert.ok(cited, `the citation must name the document and the page: ${f.cite}`);
      assert.ok(cited[1].length > 0 && Number(cited[2]) > 0, f.cite);
      assert.ok(f.href.endsWith("/fanuc-0if-mc.json"), f.href);
      assert.ok(f.fact.length > 0, "the finding must quote the fact");
    }

    // 3. Every control in the picker lints the seeded program.
    const runs = await evaluate(
      `(() => {
        const select = document.getElementById("control");
        const out = [];
        for (const option of [...select.options]) {
          select.value = option.value;
          select.dispatchEvent(new Event("change"));
          out.push({
            id: option.value,
            title: option.textContent,
            status: document.getElementById("status").textContent,
            shown: document.querySelectorAll("#findings li").length,
          });
        }
        return out;
      })()`,
    );
    assert.equal(runs.length, expected.length, "one run per control in the picker");
    const count = (run) => {
      const m = /^(\d+)/.exec(run.status);
      return m ? Number(m[1]) : 0;
    };
    for (const run of runs) {
      assert.match(run.status, DONE, `${run.id}: ${run.status}`);
      // The status must name the control just selected: without a re-lint a control would pass
      // on the previous control's result (the review of PR #131).
      assert.ok(
        run.status.includes(` for ${run.title}.`),
        `${run.id}: the status names another control: ${run.status}`,
      );
      assert.equal(
        run.shown,
        count(run),
        `${run.id}: the findings list and the status disagree`,
      );
    }

    // 4. A file over the size limit is refused and never read (CamCraftLabs#379, smoke-size.mjs).
    const big = await checkSize(evaluate);

    // 5. The taper check of a wire EDM control (CamCraftLabs#1086, smoke-taper.mjs).
    const taper = await checkTaper(evaluate);

    // The console must stay clean: no errors and no CSP violations (CamCraftLabs#96 item 1).
    assert.equal(errors.length, 0, `the browser console must stay clean:\n  ${errors.join("\n  ")}`);

    console.log(`browser: ${chrome} (headless)`);
    console.log(`picker: ${picker.length} controls, equal to the engine's built-in list`);
    for (const f of findings) {
      const cited = /Source: (.+), page (\d+)\./.exec(f.cite);
      console.log(`seeded program: ${f.line} ${f.rule} — ${cited[1]}, page ${cited[2]}`);
    }
    console.log("every control lints the seeded program:");
    for (const run of runs) console.log(`  ${run.id}: ${count(run)} finding(s)`);
    console.log(big);
    console.log(taper);
    console.log(`console: 0 errors, ${warnings.length} warning(s)`);
    for (const warning of warnings) console.log(`  warning: ${warning}`);
    console.log("smoke test passed");
  } finally {
    await cleanup();
  }
}

main().catch((error) => {
  console.error(`smoke test failed: ${error?.stack ?? error}`);
  process.exitCode = 1;
});
