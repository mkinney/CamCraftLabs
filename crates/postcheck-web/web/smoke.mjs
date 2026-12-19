// Headless-browser smoke test of the built page (CamCraftLabs#663). Serves the build folder, opens
// the page in Google Chrome or Chromium and checks what a person would: the seeded program shows its
// four findings with document and page, what was not checked is named, typed limits are used, a limit
// that is not clear stops the check, an edit takes the old result away, a dropped file is checked, a
// file chosen again under the same name is read again, and the console stays clean (no errors, no CSP
// violations). Original code; the browser part and the server are the test files of the machinability
// and nc-lint pages. No npm packages: Node 22+.
// Usage: node crates/postcheck-web/web/smoke.mjs <build-dir> [--chrome <path>]

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { close, connect, findChrome, launch, sleep } from "../../machinability-web/web/chrome.mjs";
import { startServer } from "../../nclint-web/web/smoke-server.mjs";

// What the page shows. Run in the page.
const SHOWN = `(() => {
  const all = (sel) => [...document.querySelectorAll(sel)].map((e) => e.textContent);
  return {
    status: document.getElementById("status").textContent,
    lines: all("#findings .line"),
    cites: all("#findings .cite"),
    links: [...document.querySelectorAll("#findings .cite a")].map((a) => a.href),
    coverage: !document.getElementById("coverage").hidden,
    checked: document.getElementById("checked").textContent,
    gaps: all("#gaps li"),
    limitsOpen: document.getElementById("limits").open,
  };
})()`;

// Sets a field as a person does: the value, then the events.
const type = (id, value) => `(() => {
  const e = document.getElementById(${JSON.stringify(id)});
  e.value = ${JSON.stringify(value)};
  e.dispatchEvent(new Event("input", { bubbles: true }));
  e.dispatchEvent(new Event("change", { bubbles: true }));
})()`;
const click = (id) => `document.getElementById(${JSON.stringify(id)}).click()`;
const dropFile = (name, text) => `(() => {
  const dt = new DataTransfer();
  dt.items.add(new File([${JSON.stringify(text)}], ${JSON.stringify(name)}));
  document.getElementById("drop").dispatchEvent(new DragEvent("drop", { dataTransfer: dt, bubbles: true, cancelable: true }));
})()`;
// Chooses a file as the file dialog does. Returns whether the input is empty after it: a browser
// fires no "change" for the path that the input still holds, so a new post to it would not be read.
const chooseFile = (name, text) => `(() => {
  const dt = new DataTransfer();
  dt.items.add(new File([${JSON.stringify(text)}], ${JSON.stringify(name)}));
  const input = document.getElementById("file");
  input.files = dt.files;
  input.dispatchEvent(new Event("change", { bubbles: true }));
  return input.files.length === 0;
})()`;

async function steps(evaluate, shown) {
  await shown((s) => s.status.startsWith("Ready."), "the page is ready");
  const controls = await evaluate(`document.querySelectorAll("#control option").length`);
  assert.equal(controls, 4, "the picker lists the four controls");

  await evaluate(click("example"));
  let s = await shown((x) => x.coverage, "the seeded program");
  assert.equal(s.status, "2 errors and 2 warnings for Tormach PathPilot (mill).");
  assert.deepEqual(s.lines, ["Line 10", "Line 12", "Line 17", "Line 20"]);
  for (const c of s.cites) assert.match(c, /^Source: .+, page \d+\. The rules of this control$/);
  for (const l of s.links) assert.match(l, /\/bindings\/tormach-pathpilot\.json$/);
  assert.match(s.checked, /^Read \d+ blocks: 4 feed moves, 1 arc \(1 with/);
  assert.match(s.gaps.join("\n"), /no machine limit is typed in: travel X, travel Y, travel Z, highest spindle speed, highest feed\./);

  await evaluate(type("spindle-max", "2000"));
  s = await shown((x) => x.lines.length === 5, "a typed spindle maximum");
  assert.equal(s.lines[0], "Line 6");
  assert.equal(s.cites[0], "Your machine limits: typed on this page.");
  assert.doesNotMatch(s.gaps.join("\n"), /spindle speed/);

  await evaluate(type("x-min", "-5"));
  s = await shown((x) => x.status.startsWith("Cannot check."), "a limit with one end");
  assert.equal(s.status, "Cannot check. Machine limits: Travel X: give both ends.");
  assert.ok(s.limitsOpen && !s.coverage && s.lines.length === 0, "no result stands under the message");
  await evaluate(type("x-min", ""));
  await shown((x) => x.lines.length === 5, "the limit taken away");

  await evaluate(type("control", "fanuc-0if-mc"));
  s = await shown((x) => x.status.includes("FANUC"), "another control");
  assert.match(s.gaps.join("\n"), /no cited rule for it: .*modal groups/);

  await evaluate(type("program", "G0 X1"));
  s = await shown((x) => x.status.startsWith("The program changed."), "an edit");
  assert.ok(!s.coverage && s.lines.length === 0, "an edit takes the old result away");

  const clean = "G20 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z1\nG1 Z-0.1 F10\nG65 P9000\nM30\n";
  await evaluate(dropFile("part.nc", clean));
  s = await shown((x) => x.coverage, "a dropped file");
  assert.match(s.status, /^No findings for FANUC .*not a guarantee.* could not be checked: see below\.$/);
  assert.match(s.gaps.join("\n"), /lines? 8/);

  assert.ok(await evaluate(chooseFile("part.nc", clean)), "the input is empty after a file is chosen");
  await shown((x) => x.status.startsWith("No findings for FANUC"), "a chosen file");
  // S9000 on line 5 is over the 2000 rpm typed above.
  assert.ok(await evaluate(chooseFile("part.nc", clean.replace("S1000", "S9000"))), "and after the next one");
  s = await shown((x) => x.lines.length === 1, "the same file name with a new program");
  assert.deepEqual(s.lines, ["Line 5"]);

  // With no example file to load, the page says so and the program stays.
  await evaluate(`(() => { const real = window.fetch; window.fetch = async () => { window.fetch = real; return new Response("<html>", { status: 404 }); }; })()`);
  await evaluate(click("example"));
  s = await shown((x) => x.status.startsWith("The example did not load"), "a missing example");
  assert.equal(s.status, "The example did not load: HTTP 404");
  assert.match(await evaluate(`document.getElementById("program").value`), /S9000/);
}

async function main() {
  const argv = process.argv.slice(2);
  const at = argv.indexOf("--chrome");
  const given = at >= 0 ? argv.splice(at, 2)[1] : (process.env.CHROME_PATH ?? null);
  assert.ok(argv[0], "usage: node smoke.mjs <build-dir> [--chrome <path>]");
  const { server, url } = await startServer(resolve(argv[0]));
  let browser = null;
  let ws = null;
  const errors = [];
  const watchdog = setTimeout(() => (console.error("smoke test timed out"), process.exit(1)), 150_000);
  try {
    browser = await launch(findChrome(given));
    const conn = await connect(browser);
    ws = conn.ws;
    const api = conn.api;
    api.on((m) => {
      if (m.method === "Runtime.exceptionThrown") errors.push(`uncaught: ${m.params.exceptionDetails.exception?.description}`);
      if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") errors.push(`console.error: ${m.params.args.map((x) => x.value ?? x.description).join(" ")}`);
      if (m.method === "Log.entryAdded" && m.params.entry.level === "error") errors.push(`${m.params.entry.source}: ${m.params.entry.text}`);
    });
    await api.send("Runtime.enable");
    await api.send("Log.enable");
    const evaluate = async (expression) => {
      const r = await api.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert.ok(!r.exceptionDetails, `the page script failed: ${r.exceptionDetails?.exception?.description}`);
      return r.result.value;
    };
    const shown = async (test, what) => {
      let s = null;
      for (const deadline = Date.now() + 30_000; Date.now() < deadline; await sleep(50)) {
        // While the page loads its context can vanish: ask again.
        s = await evaluate(SHOWN).catch(() => null);
        if (s && test(s)) return s;
      }
      throw new Error(`${what}: not shown in 30 s (the page: ${JSON.stringify(s)})`);
    };
    await api.send("Page.navigate", { url });
    await steps(evaluate, shown);
    assert.deepEqual(errors, [], "the browser console must stay clean");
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
