// Headless-browser checks of CamCraftLabs#333, run by smoke.mjs: the key under the 3D view is a
// list with one line per item and each swatch at the left of its own line, at 1366 x 768 and at a
// phone width; and the line under the file chooser names the file being checked. Original code on
// the DevTools protocol. `evaluate(expression)` runs in the page; `api.send` sends a DevTools command.

import assert from "node:assert/strict";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

// The line under the chooser: its text, and whether it shows.
export const FILE_NAME = `(() => {
  const e = document.getElementById("file-name");
  return { text: e.textContent, shown: !e.hidden && e.getClientRects().length > 0 };
})()`;

// Asserts that the line names `name` (or is hidden, for null).
export async function expectFileName(evaluate, name, where) {
  const got = await evaluate(FILE_NAME);
  const want = name ? { text: `Checking: ${name}`, shown: true } : { text: "", shown: false };
  assert.deepEqual(got, want, `${where}: the line under the file chooser`);
}

// Where each item of the key and its swatch lie, with the page scrolled so the 3D view sticks at
// the top. The text start of an item is the first box of its text (not of its swatch).
const KEY = `(() => {
  document.getElementById("clear").click();
  document.getElementById("workspace").scrollIntoView();
  const items = [...document.querySelectorAll("#view-key > li")].map((li) => {
    const r = li.getBoundingClientRect();
    const text = [...li.childNodes].find((n) => n.nodeType === 3 && n.textContent.trim());
    const range = document.createRange();
    range.selectNodeContents(text);
    const first = range.getClientRects()[0];
    const sw = [...li.querySelectorAll(".sw")].map((s) => {
      const b = s.getBoundingClientRect();
      return { kind: s.classList[1], top: b.top, bottom: b.bottom, left: b.left, right: b.right };
    });
    return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, textLeft: first.left, firstTop: first.top, firstBottom: first.bottom, sw };
  });
  const box = (id) => {
    const b = document.getElementById(id).getBoundingClientRect();
    return { top: b.top, bottom: b.bottom, left: b.left, right: b.right };
  };
  return { items, pane: box("pane"), top: box("pane-top"), drop: box("drop"), name: box("file-name"), chooser: box("file"),
    width: innerWidth, height: innerHeight, scrollWidth: document.documentElement.scrollWidth };
})()`;

// The key at one screen size: one line box per item, each below the one before; the swatches of
// "faces of the chosen finding", "longer than the travel or stock" and "more than 70 %" at the left
// of their own item, on its first line; every item's text starting at the same place; nothing wider
// than the screen. `whole` (wide screen): the whole pane (view and key) fits the screen height.
// Otherwise (phone): the key is not in the sticky block, which leaves a third of the screen for the
// list.
function checkAt(k, where, whole) {
  assert.equal(k.items.length, 6, `${where}: six items in the key`);
  for (let i = 1; i < k.items.length; i += 1) {
    assert.ok(k.items[i].top >= k.items[i - 1].bottom - 0.5, `${where}: item ${i + 1} is below item ${i}: ${JSON.stringify(k.items)}`);
  }
  assert.deepEqual(k.items.map((x) => x.sw.map((s) => s.kind)), [["selected"], [], [], [], ["will_fail"], ["costly"]], `${where}: one swatch on its own line`);
  const start = k.items[0].textLeft;
  for (const [i, x] of k.items.entries()) {
    assert.ok(Math.abs(x.textLeft - start) < 1, `${where}: item ${i + 1} text starts at ${x.textLeft}, not ${start}`);
    assert.ok(x.right <= k.width, `${where}: item ${i + 1} inside the screen width`);
    for (const s of x.sw) {
      assert.ok(s.right <= x.textLeft && s.left >= x.left - 0.5, `${where}: the ${s.kind} swatch is left of its text: ${JSON.stringify(x)}`);
      // The centre of the swatch within the first text box: the swatch can be a little taller than
      // the glyphs of the font (16.4 px against 16 px on the CI runner).
      const mid = (s.top + s.bottom) / 2;
      assert.ok(mid >= x.firstTop && mid <= x.firstBottom, `${where}: the ${s.kind} swatch is on its item's first line: ${JSON.stringify(x)}`);
    }
  }
  assert.ok(k.scrollWidth <= k.width, `${where}: no sideways scrolling (${k.scrollWidth} > ${k.width})`);
  if (whole) assert.ok(k.pane.bottom <= k.height + 0.5, `${where}: the whole key shows beside the list: pane ends at ${k.pane.bottom} of ${k.height}`);
  else {
    assert.ok(k.items[0].top >= k.top.bottom - 0.5, `${where}: the key is under the sticky view block: ${JSON.stringify(k)}`);
    assert.ok(k.top.bottom <= (k.height * 2) / 3, `${where}: the sticky view block ends at ${k.top.bottom} of ${k.height}`);
  }
}

// The key and the file name line at 1366 x 768 and at a phone width (390 x 844). The example part
// is loaded and the view shown; `name`: the file the line names.
export async function checkKey(api, evaluate, name) {
  const at = (width, height) => api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  const out = [];
  for (const [width, height, whole, scheme] of [
    [1366, 768, true, "light"],
    [1366, 768, true, "dark"],
    [390, 844, false, "light"],
    [390, 844, false, "dark"],
  ]) {
    await at(width, height);
    // The theme follows the system setting while the toggle is on Auto (theme.js).
    await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    await sleep(300);
    const where = `${width}x${height} ${scheme}`;
    assert.equal(await evaluate(`document.documentElement.dataset.themeEffective`), scheme, `${where}: the theme in force`);
    const k = await evaluate(KEY);
    checkAt(k, where, whole);
    // The file name: under the chooser, inside the drop box.
    await expectFileName(evaluate, name, where);
    const inDrop = k.name.left >= k.drop.left && k.name.right <= k.drop.right && k.name.bottom <= k.drop.bottom;
    assert.ok(inDrop && k.name.top >= k.chooser.bottom - 0.5, `${where}: the name is under the chooser in the drop box: ${JSON.stringify(k)}`);
    const end = whole ? `pane ends at ${Math.round(k.pane.bottom)} px` : `sticky view block ends at ${Math.round(k.top.bottom)} px`;
    out.push(`${where}: key ${Math.round(k.items[0].top)}-${Math.round(k.items[5].bottom)} px, ${end}`);
  }
  await api.send("Emulation.clearDeviceMetricsOverride");
  await api.send("Emulation.setEmulatedMedia", { features: [] });
  await sleep(200);
  return `view key (CamCraftLabs#333): ${out.join("; ")}`;
}
