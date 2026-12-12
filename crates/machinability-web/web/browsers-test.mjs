// The wheel and the Full screen button of the 3D view (CamCraftLabs#382) and a dropped SolidCraft design
// (CamCraftLabs#430) in Firefox and Safari; Chrome has them in smoke.mjs. Serves the build folder, starts the browser through its own WebDriver server
// (geckodriver, or safaridriver on a Mac where remote automation is on), loads the example part and
// runs full-checks.mjs with real clicks, wheel turns and keys. Original code on the W3C WebDriver
// standard (https://www.w3.org/TR/webdriver2/); no npm packages: Node 22+.
// Usage: node crates/machinability-web/web/browsers-test.mjs <build-dir> firefox|safari

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";
import { sleep } from "./chrome.mjs";
import { checkWheelAndFull } from "./full-checks.mjs";
import { readDesign } from "./smoke-designs.mjs";
import { DROP_IN_PAGE } from "./smoke-drop.mjs";

const PORT = 4457;
const BROWSERS = {
  firefox: {
    command: ["geckodriver", "--port", String(PORT)],
    // The window starts at its size: after full screen, Firefox goes back to the size it started with,
    // not to one that WebDriver set later.
    capabilities: { browserName: "firefox", "moz:firefoxOptions": { args: ["-width", "1000", "-height", "660"], prefs: { "webgl.force-enabled": true } } },
    sized: true,
  },
  safari: { command: ["safaridriver", "-p", String(PORT)], capabilities: { browserName: "safari" } },
};
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf"; // the standard's key of an element

async function call(method, path, body) {
  const r = await fetch(`http://localhost:${PORT}${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: method === "POST" ? JSON.stringify(body ?? {}) : undefined,
  });
  const { value } = await r.json();
  if (!r.ok) throw new Error(`WebDriver ${method} ${path}: ${value?.error}: ${value?.message}`);
  return value;
}

async function open(capabilities) {
  for (const deadline = Date.now() + 20_000; ; await sleep(200)) {
    const status = await call("GET", "/status").catch(() => null);
    if (status?.ready) break;
    assert.ok(Date.now() < deadline, "the WebDriver server did not start");
  }
  return call("POST", "/session", { capabilities: { alwaysMatch: capabilities } });
}

function driver(session) {
  const at = `/session/${session}`;
  const actions = (list) => call("POST", `${at}/actions`, { actions: list });
  const evaluate = (expression) => call("POST", `${at}/execute/sync`, { script: `return ${expression}`, args: [] });
  return {
    evaluate,
    async click(selector) {
      const e = await call("POST", `${at}/element`, { using: "css selector", value: selector });
      await call("POST", `${at}/element/${e[ELEMENT]}/click`);
    },
    async wheel(selector, deltaY) {
      const p = await evaluate(
        `(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: Math.round((r.left + r.right) / 2), y: Math.round((r.top + r.bottom) / 2) }; })()`,
      );
      // The mouse goes there first, as a person's does: Safari gives the turns of one wheel gesture
      // to the element it began on until the mouse moves.
      const move = { type: "pointerMove", origin: "viewport", duration: 50 };
      await actions([{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [{ ...move, x: p.x - 3, y: p.y }, { ...move, ...p }] }]);
      await actions([{ type: "wheel", id: "wheel", actions: [{ type: "scroll", ...p, deltaX: 0, deltaY, duration: 0, origin: "viewport" }] }]);
    },
    async esc() {
      const value = "";
      await actions([{ type: "key", id: "keys", actions: [{ type: "keyDown", value }, { type: "keyUp", value }] }]);
    },
  };
}

async function main() {
  const [dir, name] = process.argv.slice(2);
  const browser = BROWSERS[name];
  assert.ok(dir && browser, "usage: node browsers-test.mjs <build-dir> firefox|safari");
  const watchdog = setTimeout(() => (console.error("browser test timed out"), process.exit(1)), 480_000);
  const { server, url } = await startServer(resolve(dir));
  const child = spawn(browser.command[0], browser.command.slice(1), { stdio: "inherit" });
  let failed = null; // the server program did not start
  child.once("error", (e) => (failed = e));
  let session = null;
  try {
    const s = await open(browser.capabilities).catch((e) => {
      throw failed ?? e;
    });
    session = s.sessionId;
    // Inside the 1024x768 screen of the CI runner, else the window comes back from full screen smaller.
    if (!browser.sized) await call("POST", `/session/${session}/window/rect`, { x: 10, y: 40, width: 1000, height: 660 });
    await call("POST", `/session/${session}/url`, { url });
    const b = driver(session);
    const until = async (test, what, ms = 60_000) => {
      let text = "";
      for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(200)) {
        text = await b.evaluate(`document.getElementById("status").textContent`);
        if (test(text)) return text;
      }
      throw new Error(`${what}: no result in ${ms / 1000} s (status: ${text})`);
    };
    const ready = await until((t) => /^(Ready|The reader did not load)/.test(t), "loading");
    assert.equal(ready, "Ready. Drop a STEP file or a SolidCraft design, or choose one.", "the reader loads and WebGL is on");
    await b.evaluate(`document.getElementById("example").click()`);
    await until((t) => t.startsWith("example.step: "), "the example part");
    const line = await checkWheelAndFull(b);
    // A SolidCraft design (CamCraftLabs#430): the module worker, the unpacking of the engine's parts and
    // the engine itself work in this browser too.
    const b64 = (await readDesign("sharp_corner")).toString("base64");
    await b.evaluate(`(${DROP_IN_PAGE})("body", "sharp_corner.sc", ${JSON.stringify(b64)})`);
    const design = await until((t) => t.startsWith("sharp_corner.sc: ") || t.startsWith("Cannot "), "a SolidCraft design", 180_000);
    assert.match(design, /^sharp_corner\.sc: 1 problem in 4 places /);
    console.log(`${s.capabilities.browserName} ${s.capabilities.browserVersion}: ${line}; ${design}`);
    console.log("browser test passed");
  } finally {
    if (session) await call("DELETE", `/session/${session}`).catch(() => {});
    child.kill();
    server.close();
    server.closeAllConnections();
    clearTimeout(watchdog);
  }
}

main().catch((e) => {
  console.error(`browser test failed: ${e?.stack ?? e}`);
  process.exitCode = 1;
});
