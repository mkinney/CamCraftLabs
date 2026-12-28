// Part of tool-pages-test.mjs: the drawing of pdf2sc ends in the window, whatever stands above it, and keeps still while
// a person works (CamCraftLabs#1457). The page's own texts change with each new page and each font, so a block of our
// own above the drawing stands for them. `h`: the hands of tool-pages-test.mjs, with the example open.
// Original code; no npm packages: Node 22+.

import assert from "node:assert/strict";

const LEAST = 0.4; // of the window's height: the smallest drawing (topbar.js)

export async function drawingRoom(h) {
  const { frames } = h;
  const above = async (px) => {
    await h.run(`{ const block = document.getElementById("test-above") ?? document.createElement("div");
      block.id = "test-above";
      block.style.height = "${px}px";
      if (!block.isConnected) document.querySelector("main").prepend(block); }`);
    await frames();
  };
  const tall = async () => (await h.box("#view")).height;
  const mouse = (type, x, y) => h.api.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1 });
  const whole = async (at, height) => {
    const view = await h.box("#view");
    assert.ok(view.top >= 0 && view.bottom <= height, `${at}: the drawing is not whole in the window: ${JSON.stringify(view)}`);
    assert.ok(view.height >= LEAST * height - 1, `${at}: the drawing is too small: ${JSON.stringify(view)}`);
    return view;
  };
  await h.run(`window.loops = []; addEventListener("error", (e) => window.loops.push(e.message)); scrollTo(0, 0)`);

  for (const [width, height] of [[1280, 900], [1400, 900], [1280, 700]]) {
    await h.size(width, height);
    for (const px of [0, 60, 120]) {
      await above(px);
      await whole(`${width} x ${height}, ${px} px more above`, height);
    }
    await above(0);
    const { bottom } = await whole(`${width} x ${height}, nothing more above`, height);
    assert.ok(bottom >= 0.85 * height, `${width} x ${height}: the drawing does not grow back, it ends at ${bottom}`);
  }

  // Too much above it for a whole drawing: it stays usable, and the page scrolls.
  await h.size(1280, 900);
  await above(600);
  const low = await tall();
  assert.ok(low >= LEAST * 900 && low <= 0.6 * 900, `with little room the drawing is ${low} px high`);
  await above(0);

  // A line that comes and goes, as the page's hint does: the drawing gets smaller once, and then keeps its size.
  await above(30);
  const height = await tall();
  for (const px of [0, 30, 0]) {
    await above(px);
    assert.equal(await tall(), height, "the drawing changes its size with each line above it");
  }

  // Not under a pressed pointer, but as soon as it is up.
  await mouse("mousePressed", 300, 500);
  await mouse("mouseMoved", 340, 520); // moves the drawing
  await above(120);
  assert.equal(await tall(), height, "the drawing changes its size under a pressed pointer");
  await mouse("mouseReleased", 340, 520);
  await frames();
  await whole("after the pointer is up", 900);

  // Scrolled down, where the drawing sticks to the upper edge: neither the page nor the drawing moves.
  // Room below: at the very end of a short page, the page itself moves when its padding changes (pdf2sc 8956a14d).
  // In the panel, not below it: the drawing sticks only while the panel beside it is the longer one.
  await h.run(`{ const room = document.createElement("div"); room.id = "test-below"; room.style.height = "600px"; document.querySelector(".panel").append(room); }`);
  await frames();
  const still = await tall();
  await h.run("scrollTo(0, 300)");
  await frames();
  const y = await h.run("scrollY");
  assert.ok(y > 100, `the page does not scroll: ${y}`);
  await h.run(`document.querySelector(".panel, main").style.paddingBottom = "5px"`); // measured again
  await frames();
  assert.deepEqual([await tall(), await h.run("scrollY")], [still, y], "scrolled down, the drawing or the page moves");
  await h.run(`document.querySelector(".panel, main").style.paddingBottom = ""; document.getElementById("test-above").remove(); document.getElementById("test-below").remove(); scrollTo(0, 0)`);
  await frames();

  // No loop: while nothing changes, nothing is written.
  const writes = await h.run(`new Promise((ok) => { let n = 0; const seen = new MutationObserver((m) => { n += m.length; });
    seen.observe(document.documentElement, { attributes: true, subtree: true, attributeFilter: ["style"] });
    setTimeout(() => { seen.disconnect(); ok(n); }, 500); })`);
  assert.deepEqual([writes, await h.run("window.loops")], [0, []], "the observer runs in a loop");
}
