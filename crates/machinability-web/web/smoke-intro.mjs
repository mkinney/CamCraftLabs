// Headless-browser checks of the top of the page (CamCraftLabs#330), run by smoke.mjs: a dropped
// SolidCraft design gets the one-sentence pointer to the plugin (not an error) and fetches nothing;
// the file chooser takes .step and .stp only; the intro, the drop box and its "More" fit at
// 1366 x 768 and at a phone width without sideways scrolling or overlap. Original code on the
// DevTools protocol.
// `evaluate(expression)` runs in the page; `dropInPage` is smoke.mjs's page function that drops a
// file (selector, name, base64); `shown()` reads the result.

import assert from "node:assert/strict";
import { sleep } from "./chrome.mjs";
import { pluginPointer } from "./files.js";

// The blocks of the top of the page, in page order: each is measured, none may overlap the next.
const BLOCKS = ["header.top", "p.lead", "p.examples", "p.privacy", "#drop label", "#file", "#drop-hint", "#sc-more"];

const LAYOUT = `(() => {
  const r = (e) => { const b = e.getBoundingClientRect(); return { top: b.top, bottom: b.bottom, left: b.left, right: b.right }; };
  const blocks = ${JSON.stringify(BLOCKS)}.map((s) => ({ s, ...r(document.querySelector(s)) }));
  return {
    width: innerWidth, height: innerHeight, scrollWidth: document.documentElement.scrollWidth,
    blocks, drop: r(document.getElementById("drop")),
    more: {
      open: document.getElementById("sc-more").open, box: r(document.getElementById("sc-more")),
      note: r(document.getElementById("sc-note")), shown: document.getElementById("sc-note").checkVisibility(),
    },
  };
})()`;

function checkFit(l, where) {
  assert.ok(l.scrollWidth <= l.width, `${where}: no sideways scrolling (${l.scrollWidth} > ${l.width})`);
  for (const b of l.blocks) assert.ok(b.left >= 0 && b.right <= l.width + 0.5, `${where}: ${b.s} inside the width: ${JSON.stringify(b)}`);
  for (let i = 1; i < l.blocks.length; i += 1) {
    const [a, b] = [l.blocks[i - 1], l.blocks[i]];
    assert.ok(b.top >= a.bottom - 0.5, `${where}: ${b.s} overlaps ${a.s}: ${JSON.stringify([a, b])}`);
  }
}

// The page's second example button (CamCraftLabs#267): the bundled demo STEP gives the rule of
// each place in `want` (expected.json, the six sides, which the caller has chosen). `until(test,
// what)` waits for a status line. Returns one line for the smoke test's report.
export async function checkDemo({ evaluate, until, shown, want }) {
  await evaluate(`document.getElementById("example-demo").click()`);
  const s = await until((x) => x.startsWith("machinability_demo.step: ") || x.startsWith("Cannot check"), "the demo example button");
  assert.match(s, new RegExp(`^machinability_demo\\.step: \\d+ problems? in ${want.length} places `), "the demo example button");
  const r = await shown();
  assert.ok(r.scoreShown && r.again, `machinability_demo.step: score shown, "check again" on`);
  assert.deepEqual(r.rules, want, "machinability_demo.step: the findings of expected.json");
  return `the demo example button: ${s.split(" (")[0].slice("machinability_demo.step: ".length)}`;
}

// Returns one line for the smoke test's report.
export async function checkIntro({ api, evaluate, dropInPage, shown }) {
  const drop = (selector, name, text) =>
    evaluate(`(${dropInPage})(${JSON.stringify(selector)}, ${JSON.stringify(name)}, ${JSON.stringify(Buffer.from(text).toString("base64"))})`);
  // A design dropped on the page and on the drop box: the pointer, the old result cleared, no fetch.
  for (const [selector, name] of [["body", "bracket.sc"], ["#drop", "Bracket.solidcraft"]]) {
    const step = await drop(selector, name, "PK\u0003\u0004 a design");
    assert.equal(step.dropTaken, true, `the drop of ${name} is taken, not opened by the browser`);
    const r = await shown();
    assert.equal(r.status, pluginPointer(name), `${name}: the pointer to the plugin`);
    assert.deepEqual([r.rules, r.scoreShown, r.again], [[], false, false], `${name}: the old result is cleared`);
  }
  const fetched = await evaluate(`performance.getEntriesByType("resource").map((e) => e.name).filter((n) => /machinability_sc|design\\.js/.test(n))`);
  assert.deepEqual(fetched, [], "a design fetches no design reader");
  assert.equal(await evaluate(`document.getElementById("file").getAttribute("accept")`), ".step,.stp");

  // Layout: the laptop size the issue names, and a phone.
  const out = [];
  for (const [width, height, mobile, name] of [[1366, 768, false, "1366x768"], [390, 844, true, "phone 390x844"]]) {
    await api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: mobile ? 3 : 1, mobile });
    await evaluate(`scrollTo(0, 0)`);
    await sleep(300);
    const closed = await evaluate(LAYOUT);
    assert.equal(closed.more.open, false, `${name}: More is closed at first`);
    assert.equal(closed.more.shown, false, `${name}: the text behind More is hidden`);
    checkFit(closed, `${name}, More closed`);
    // The whole drop box (title, chooser, hint, More) is on the first screen.
    assert.ok(closed.drop.bottom <= height, `${name}: the drop box ends at ${closed.drop.bottom} px, below the first screen`);
    await evaluate(`document.querySelector("#sc-more summary").click()`);
    await sleep(100);
    const open = await evaluate(LAYOUT);
    assert.equal(open.more.open, true, `${name}: More opens`);
    assert.ok(open.more.shown && open.more.note.bottom - open.more.note.top > 20, `${name}: the text behind More shows`);
    assert.ok(open.more.box.bottom - closed.more.box.bottom > 20, `${name}: the More box grows when it opens`);
    assert.ok(open.scrollWidth <= open.width && open.more.note.right <= open.width + 0.5, `${name}: More open fits the width`);
    await evaluate(`document.querySelector("#sc-more summary").click()`);
    out.push(`${name}: drop box ${Math.round(closed.drop.top)}-${Math.round(closed.drop.bottom)} px, no sideways scroll, More opens to ${Math.round(open.more.note.bottom - open.more.note.top)} px`);
  }
  await api.send("Emulation.clearDeviceMetricsOverride");
  await sleep(200);
  return `design drops (.sc on the page, .solidcraft on the box): the plugin pointer, nothing fetched; accept .step,.stp; ${out.join("; ")}`;
}
