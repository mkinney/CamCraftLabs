// Headless-browser checks of the top of the page (CamCraftLabs#330), run by smoke.mjs: the intro, the
// drop box and its "More" fit at 1366 x 768 and at a phone width without sideways scrolling or
// overlap; a file over the size limit, STEP or design, is not read (CamCraftLabs#379). Dropped designs
// are in smoke-designs.mjs. Original code on the DevTools protocol.
// `evaluate(expression)` runs in the page; `dropInPage` is smoke.mjs's page function that drops a
// file (selector, name, base64); `shown()` reads the result.

import assert from "node:assert/strict";
import { sleep } from "./chrome.mjs";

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
  const size = await checkSize({ evaluate, dropInPage, shown });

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
  return `${size}; ${out.join("; ")}`;
}

// CamCraftLabs#379: a STEP file and a design over the size limit are refused by their size and never
// read. The dropped file is a small stand-in whose size says 3 GB and whose reads are counted.
// Returns one line for the report.
async function checkSize({ evaluate, dropInPage, shown }) {
  await evaluate(`(() => {
    const size = Object.getOwnPropertyDescriptor(Blob.prototype, "size");
    const read = Blob.prototype.arrayBuffer;
    const t = (window.sizeTest = { reads: 0 });
    Object.defineProperty(Blob.prototype, "size", { configurable: true, get() { return 3 * 1024 ** 3; } });
    Blob.prototype.arrayBuffer = function () { t.reads += 1; return read.call(this); };
    t.restore = () => {
      Object.defineProperty(Blob.prototype, "size", size);
      Blob.prototype.arrayBuffer = read;
      delete window.sizeTest;
    };
  })()`);
  const b64 = JSON.stringify(Buffer.from("ISO-10303-21;").toString("base64"));
  for (const name of ["big.step", "big.sc"]) {
    await evaluate(`(${dropInPage})("body", ${JSON.stringify(name)}, ${b64})`);
    await sleep(100);
    const r = await shown();
    assert.equal(r.status, `${name} is larger than 64 MB, the most this page reads. It was not read.`);
    assert.deepEqual([r.rules, r.scoreShown, r.again], [[], false, false], `${name}: no result`);
    assert.equal(await evaluate(`window.sizeTest.reads`), 0, `${name} was not read`);
  }
  await evaluate(`window.sizeTest.restore()`);
  return "a 3 GB STEP file and design: refused by their size, not read";
}
