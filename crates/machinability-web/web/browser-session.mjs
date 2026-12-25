// Calls a WebDriver server and opens the session of a browser test (browsers-test.mjs). Original code on the W3C
// WebDriver standard (https://www.w3.org/TR/webdriver2/, its error "session not created"); no npm packages.

import assert from "node:assert/strict";
import { sleep } from "./chrome.mjs";

// call(method, path, body) for the server at `base`. A refusal is an Error with the standard's name of it in `code`.
export function webDriver(base, get = fetch) {
  return async (method, path, body) => {
    const r = await get(`${base}${path}`, {
      method,
      headers: { "content-type": "application/json" },
      body: method === "POST" ? JSON.stringify(body ?? {}) : undefined,
    });
    const { value } = await r.json();
    if (!r.ok) throw Object.assign(new Error(`WebDriver ${method} ${path}: ${value?.error}: ${value?.message}`), { code: value?.error });
    return value;
  };
}

// Waits for the server and opens a session. A browser that does not come up in the time that the driver gives it
// (Safari on a busy CI runner, CamCraftLabs#1308) is asked for again: nothing of the page has run by then. Any other
// error, and the last try, fail the test.
export async function openSession(call, capabilities, { tries = 3, pause = 5_000, wait = 20_000, log = console.log } = {}) {
  for (const deadline = Date.now() + wait; ; await sleep(200)) {
    const status = await call("GET", "/status").catch(() => null);
    if (status?.ready) break;
    assert.ok(Date.now() < deadline, "the WebDriver server did not start");
  }
  for (let n = 1; ; n += 1) {
    try {
      return await call("POST", "/session", { capabilities: { alwaysMatch: capabilities } });
    } catch (e) {
      if (e.code !== "session not created" || n >= tries) throw e;
      log(`the browser did not start (try ${n} of ${tries}): ${e.message}`);
      await sleep(pause);
    }
  }
}
