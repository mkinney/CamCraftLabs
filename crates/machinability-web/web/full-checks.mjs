// The checks of CamCraftLabs#382 in a real browser: the wheel over the 3D view zooms it and does not
// scroll the page, and the Full screen button enters and leaves. Used in Chrome by smoke.mjs
// (smoke-full.mjs) and on the live page (live-use.mjs), and in Firefox and Safari by
// browsers-test.mjs. Original code. A part must be loaded.
//
// The browser is driven through `b`: evaluate(expression), click(selector) as a real mouse click,
// wheel(selector, dy) as a real wheel turn at the middle of the element, and esc() as a key press
// (or null when the driver cannot send one to the browser).

import assert from "node:assert/strict";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

export const STATE = `(() => {
  const box = (id) => {
    const r = document.getElementById(id).getBoundingClientRect();
    return { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
  };
  const c = document.getElementById("view");
  const pane = document.getElementById("pane");
  return {
    wheels: window.wheelsSeen?.slice(-4) ?? [],
    y: scrollY, win: [innerWidth, innerHeight], dpr: devicePixelRatio,
    camera: JSON.parse(c.dataset.camera), glError: Number(c.dataset.glError),
    css: [c.clientWidth, c.clientHeight], pixels: [c.width, c.height],
    clean: document.querySelector("#findings > li.none") !== null,
    full: pane.classList.contains("full"),
    native: (document.fullscreenElement ?? document.webkitFullscreenElement ?? null) === pane,
    button: document.getElementById("full-screen").textContent,
    pane: box("pane"), view: box("view"), viewbar: box("viewbar"), legend: box("legend"), key: box("view-key"),
  };
})()`;

// Waits until test(state) holds; returns the state.
export async function untilState(b, test, what, ms = 10_000) {
  let s = null;
  for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(100)) {
    s = await b.evaluate(STATE);
    if (s && test(s)) return s;
  }
  throw new Error(`${what}: not in ${ms / 1000} s: ${JSON.stringify(s)}`);
}

// The canvas has as many pixels as its box on the screen, so the picture is sharp and not stretched.
function sized(s, where) {
  for (const k of [0, 1]) assert.ok(Math.abs(s.pixels[k] - s.css[k] * s.dpr) <= 1, `${where}: the canvas is sized to its box: ${JSON.stringify(s)}`);
  assert.equal(s.glError, 0, `${where}: no WebGL error`);
}

// Full screen: the pane covers the window, with the finding filters, the view with its buttons, and
// the key, each on the screen.
export function checkFull(s, where) {
  assert.equal(s.button, "Exit full screen", where);
  const [w, h] = s.win;
  const near = (a, b) => Math.abs(a - b) <= 1;
  assert.ok(near(s.pane.left, 0) && near(s.pane.top, 0) && near(s.pane.right, w) && near(s.pane.bottom, h), `${where}: the pane fills the window: ${JSON.stringify(s)}`);
  // A part with no findings has no finding filters (CamCraftLabs#337).
  for (const id of [...(s.clean ? [] : ["legend"]), "view", "viewbar", "key"]) {
    const r = s[id];
    assert.ok(r.bottom - r.top > 5 && r.left >= -1 && r.top >= -1 && r.right <= w + 1 && r.bottom <= h + 1, `${where}: #${id} is on the screen: ${JSON.stringify(s)}`);
  }
  assert.ok(s.view.bottom - s.view.top > h * 0.4, `${where}: the view has most of the height: ${JSON.stringify(s)}`);
  sized(s, where);
}

// One wheel turn that the page gets as an event. A driver can lose one on the way to the page
// (safaridriver does); only then it is sent again.
async function turn(b, selector, dy) {
  const seen = () => b.evaluate("window.wheelsSeen.length");
  const n = await seen();
  for (let i = 0; i < 4; i += 1) {
    await b.wheel(selector, dy);
    for (let k = 0; k < 15; k += 1) {
      if ((await seen()) > n) return;
      await sleep(100);
    }
  }
  const s = await b.evaluate(STATE);
  // safaridriver sends none at all in full screen: there the page makes the event itself, at the
  // element under the pointer. The log line of the test says so.
  if (!s.native) throw new Error(`no wheel event reached the page over ${selector}: ${JSON.stringify(s)}`);
  b.madeWheel = true;
  await b.evaluate(`(() => {
    const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
    const at = { clientX: (r.left + r.right) / 2, clientY: (r.top + r.bottom) / 2 };
    document.elementFromPoint(at.clientX, at.clientY).dispatchEvent(new WheelEvent("wheel", { ...at, deltaY: ${dy}, bubbles: true, cancelable: true }));
  })()`);
}

// The wheel over `selector` zooms and leaves the page where it is.
async function wheelZooms(b, selector, where) {
  for (const dy of [-120, 120]) {
    const before = await b.evaluate(STATE);
    await turn(b, selector, dy);
    const after = await untilState(b, (s) => s.camera.zoom !== before.camera.zoom, `${where}: the wheel over ${selector} zooms`);
    assert.ok(dy < 0 ? after.camera.zoom > before.camera.zoom : after.camera.zoom < before.camera.zoom, `${where}: up zooms in, down zooms out`);
    await sleep(400); // a scroll of the page would show by now
    assert.equal((await b.evaluate(STATE)).y, before.y, `${where}: the page does not scroll (wheel ${dy} over ${selector})`);
  }
}

// The hint how to rotate the part (CamCraftLabs#1642) comes some time after the first result, above the
// view, and can be a line longer than the one that says "trying": the browser then moves the page by
// that line, with no wheel. So the page rests only when the hint stands.
async function untilHint(b, ms = 60_000) {
  const text = () => b.evaluate(`document.getElementById("rotate")?.textContent ?? ""`);
  for (const deadline = Date.now() + ms; /Trying the other sides/.test(await text()); await sleep(100)) {
    assert.ok(Date.now() < deadline, `the hint how to rotate the part: not in ${ms / 1000} s`);
  }
}

// The whole check. Returns a line for the log.
export async function checkWheelAndFull(b) {
  await untilHint(b);
  // Room to scroll both ways. The control: a wheel beside the view does scroll this page, so the
  // wheel turns of this test are real ones.
  await b.evaluate(`document.getElementById("stage").scrollIntoView({ block: "center" })`);
  // The last wheel events of the page, for the message of a failed check.
  await b.evaluate(`(() => {
    window.wheelsSeen = [];
    window.addEventListener("wheel", (e) => window.wheelsSeen.push([e.target.id || e.target.tagName, e.deltaY, e.cancelable, e.defaultPrevented]), { passive: true });
  })()`);
  await sleep(300);
  const start = await b.evaluate(STATE);
  assert.ok(start.y > 0, `the page is scrolled: ${JSON.stringify(start)}`);
  await wheelZooms(b, "#view", "in the page");
  await wheelZooms(b, "#full-screen", "in the page, over a button of the view");
  await turn(b, "#view-key", -120);
  await untilState(b, (s) => s.y < start.y, "the control: the wheel over the key scrolls the page");
  await sleep(500); // smooth scrolling ends

  const before = await b.evaluate(STATE);
  sized(before, "in the page");
  await b.click("#full-screen");
  await untilState(b, (s) => s.full && s.native, "the button enters the browser's full screen");
  await sleep(1000); // the animation of the window
  const full = await b.evaluate(STATE);
  checkFull(full, "full screen");
  assert.ok(full.css[0] * full.css[1] > before.css[0] * before.css[1], `the view is larger: ${before.css} to ${full.css}`);
  await wheelZooms(b, "#view", "full screen");

  const back = async (how) => {
    // The window shrinks back over some time (Firefox on a Mac): the rest is checked at its old size.
    const old = (s) => s.win[0] === before.win[0] && s.win[1] === before.win[1];
    await untilState(b, (s) => !s.full && !s.native && old(s), `${how} leaves full screen`);
    await sleep(1000);
    const s = await b.evaluate(STATE);
    assert.equal(s.button, "Full screen", how);
    assert.ok(Math.abs(s.y - before.y) <= 1, `${how}: the page is back where it was: ${s.y}, not ${before.y}`);
    assert.deepEqual(s.css, before.css, `${how}: the view has its size back`);
    sized(s, how);
  };
  await b.click("#full-screen");
  await back("the button");
  let esc = "Esc leaves";
  if (b.esc) {
    await b.click("#full-screen");
    await untilState(b, (s) => s.full && s.native, "full screen again");
    await sleep(1000);
    await b.esc();
    await back("Esc");
  } else esc = "Esc not tested (the driver has no key for the browser)";
  return `wheel: zooms over the view and its buttons, page stays at ${before.y} px; full screen: view ${before.css.join("x")} to ${full.css.join("x")} px, the button leaves, ${esc}${b.madeWheel ? "; in full screen the driver sent no wheel, so the page made the event" : ""}`;
}

// `b` for Chrome over the DevTools protocol (chrome.mjs).
export function cdpDriver(api, evaluate) {
  const middle = (selector) =>
    evaluate(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }; })()`);
  const mouse = (type, at, more = {}) => api.send("Input.dispatchMouseEvent", { type, ...at, ...more });
  return {
    evaluate,
    middle,
    async click(selector) {
      const at = await middle(selector);
      await mouse("mouseMoved", at);
      await mouse("mousePressed", at, { button: "left", clickCount: 1 });
      await mouse("mouseReleased", at, { button: "left", clickCount: 1 });
    },
    async wheel(selector, deltaY) {
      await mouse("mouseWheel", await middle(selector), { deltaX: 0, deltaY });
    },
    async esc() {
      const key = { key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 };
      await api.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...key });
      await api.send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
    },
  };
}
