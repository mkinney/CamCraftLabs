// Tests of the mouse, wheel and touch handlers of the 3D view (CamCraftLabs#382, gestures.js) and of
// the full screen toggle (fullscreen.js), on Node's own EventTarget, which keeps the rule of the
// browsers that a passive listener cannot stop an event. No browser: smoke-full.mjs and
// browsers-test.mjs run the same in real ones. Run: node --test crates/machinability-web/web/gestures.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { createFullScreen } from "./fullscreen.js";
import { addGestures, wheelFactor } from "./gestures.js";

// An event with the given fields, sent to `target`; returns whether its default was prevented.
function send(target, kind, fields = {}) {
  const e = Object.assign(new Event(kind, { cancelable: true, bubbles: true }), fields);
  target.dispatchEvent(e);
  return e.defaultPrevented;
}

function setup() {
  const stage = new EventTarget();
  const canvas = new EventTarget();
  const captured = [];
  canvas.setPointerCapture = (id) => captured.push(id);
  const log = [];
  addGestures(stage, canvas, { turn: (dx, dy) => log.push(["turn", dx, dy]), zoom: (f) => log.push(["zoom", f]) });
  return { stage, canvas, captured, log };
}
const wheel = (deltaY, more = {}) => ({ deltaX: 0, deltaY, deltaMode: 0, ctrlKey: false, ...more });
const at = (pointerId, clientX, clientY) => ({ pointerId, clientX, clientY });

test("the wheel over the stage zooms and never scrolls the page", () => {
  const { stage, log } = setup();
  assert.equal(send(stage, "wheel", wheel(-100)), true, "wheel up: the page does not scroll");
  assert.equal(send(stage, "wheel", wheel(100)), true, "wheel down: the page does not scroll");
  assert.deepEqual(log.map(([k]) => k), ["zoom", "zoom"]);
  assert.ok(log[0][1] > 1, "wheel up zooms in");
  assert.ok(log[1][1] < 1, "wheel down zooms out");
  assert.ok(Math.abs(log[0][1] * log[1][1] - 1) < 1e-12, "up and down cancel out");
  // A sideways wheel (Shift, or a trackpad) zooms nothing, and the page still stays.
  assert.equal(send(stage, "wheel", wheel(0, { deltaX: 80 })), true);
  assert.equal(log.length, 2);
});

test("a wheel in lines, a trackpad pinch and a wild wheel each zoom by a sensible step", () => {
  assert.equal(wheelFactor(wheel(-3, { deltaMode: 1 })), wheelFactor(wheel(-48)), "3 lines of 16 px");
  assert.equal(wheelFactor(wheel(1, { deltaMode: 2 })), wheelFactor(wheel(400)), "a page of 400 px");
  assert.ok(Math.abs(wheelFactor(wheel(-4, { ctrlKey: true })) - wheelFactor(wheel(-40))) < 1e-12, "a pinch step counts ten times");
  assert.equal(wheelFactor(wheel(-1e6)), Math.exp(0.5));
  assert.equal(wheelFactor(wheel(1e6, { ctrlKey: true })), Math.exp(-0.5));
  assert.equal(wheelFactor(wheel(0)), 1);
});

test("one pointer turns, two pinch to zoom, and the one left turns on from where it is", () => {
  const { canvas, captured, log } = setup();
  send(canvas, "pointermove", at(1, 5, 5));
  assert.deepEqual(log, [], "a move with nothing down does nothing");
  send(canvas, "pointerdown", at(1, 100, 100));
  send(canvas, "pointermove", at(1, 110, 95));
  assert.deepEqual(log.splice(0), [["turn", 10, -5]]);
  send(canvas, "pointerdown", at(2, 210, 95)); // 100 px apart
  send(canvas, "pointermove", at(2, 310, 95)); // 200 px apart
  send(canvas, "pointermove", at(1, 260, 95)); // 50 px apart
  assert.deepEqual(log.splice(0), [["zoom", 2], ["zoom", 0.25]], "apart zooms in, together zooms out, no turn");
  send(canvas, "pointerup", at(1, 260, 95));
  send(canvas, "pointermove", at(2, 311, 97));
  assert.deepEqual(log.splice(0), [["turn", 1, 2]], "no jump after a finger lifts");
  send(canvas, "pointercancel", at(2, 0, 0));
  send(canvas, "pointermove", at(2, 400, 400));
  assert.deepEqual(log, []);
  assert.deepEqual(captured, [1, 2]);
});

test("Safari's pinch events zoom on a trackpad, and only stop the page zoom on a touch screen", () => {
  const { stage, canvas, log } = setup();
  assert.equal(send(stage, "gesturestart", { scale: 1 }), true);
  assert.equal(send(stage, "gesturechange", { scale: 2 }), true);
  assert.equal(send(stage, "gesturechange", { scale: 3 }), true);
  assert.equal(send(stage, "gestureend", { scale: 3 }), true);
  send(stage, "gesturestart", { scale: 1 });
  send(stage, "gesturechange", { scale: 0.5 });
  assert.deepEqual(log.splice(0), [["zoom", 2], ["zoom", 1.5], ["zoom", 0.5]]);
  send(canvas, "pointerdown", at(1, 0, 0));
  send(canvas, "pointerdown", at(2, 10, 0));
  assert.equal(send(stage, "gesturechange", { scale: 2 }), true);
  assert.deepEqual(log, [], "the fingers' own pointer events zoom there");
});

// --- fullscreen.js ---

const classes = () => {
  const set = new Set();
  return { has: (c) => set.has(c), toggle: (c, on) => (on ? set.add(c) : set.delete(c)) };
};
// api: "standard", "webkit" (no promises), "none" or "refuses".
function page(api) {
  const doc = new EventTarget();
  const pane = { classList: classes() };
  const button = Object.assign(new EventTarget(), { textContent: "Full screen" });
  doc.documentElement = { classList: classes() };
  const win = { scrollX: 0, scrollY: 700, scrollTo: (x, y) => Object.assign(win, { scrollX: x, scrollY: y }) };
  const set = (el) => {
    doc[api === "webkit" ? "webkitFullscreenElement" : "fullscreenElement"] = el;
    win.scrollY = 120; // the page got shorter and jumped
    doc.dispatchEvent(new Event(api === "webkit" ? "webkitfullscreenchange" : "fullscreenchange"));
  };
  if (api === "standard") {
    doc.fullscreenElement = null;
    pane.requestFullscreen = async () => set(pane);
    doc.exitFullscreen = async () => set(null);
  } else if (api === "webkit") {
    doc.webkitFullscreenElement = null;
    pane.webkitRequestFullscreen = () => set(pane);
    doc.webkitExitFullscreen = () => set(null);
  } else if (api === "refuses") {
    doc.fullscreenElement = null;
    // Both signs of a refusal, as browsers give them.
    pane.requestFullscreen = async () => {
      doc.dispatchEvent(new Event("fullscreenerror"));
      throw new TypeError("not allowed");
    };
  }
  const changes = [];
  const full = createFullScreen(pane, button, (on) => changes.push(on), doc, win);
  const click = async () => {
    button.dispatchEvent(new Event("click"));
    await new Promise((done) => setImmediate(done));
  };
  const key = (k) => {
    const e = Object.assign(new Event("keydown", { cancelable: true }), { key: k });
    doc.dispatchEvent(e);
    return e.defaultPrevented;
  };
  const on = () => [pane.classList.has("full"), doc.documentElement.classList.has("view-full"), button.textContent];
  return { doc, win, full, changes, click, key, on, set };
}
const ON = [true, true, "Exit full screen"];
const OFF = [false, false, "Full screen"];

for (const [api, mode] of [["standard", "native"], ["webkit", "native"], ["none", "overlay"], ["refuses", "overlay"]])
  test(`the button enters and leaves full screen: ${api} API, ${mode}`, async () => {
    const p = page(api);
    await p.click();
    assert.deepEqual([p.full.mode(), ...p.on()], [mode, ...ON]);
    p.win.scrollY = 120;
    await p.click();
    assert.deepEqual([p.full.mode(), ...p.on()], [null, ...OFF]);
    assert.equal(p.win.scrollY, 700, "the page is back where it was");
    assert.deepEqual(p.changes, [true, false], "the canvas is sized once on the way in and once on the way out");
  });

test("Esc leaves: by the browser itself, or by the key where the page gets it", async () => {
  const own = page("standard");
  await own.click();
  own.set(null); // what a desktop browser does on Esc; the page sees no key
  assert.deepEqual([own.full.mode(), ...own.on()], [null, ...OFF]);
  await own.click();
  assert.equal(own.key("Escape"), true, "a key that does reach the page leaves too");
  await new Promise((done) => setImmediate(done));
  assert.deepEqual([own.full.mode(), ...own.on()], [null, ...OFF]);
  const overlay = page("none");
  assert.equal(overlay.key("Escape"), false, "not in full screen: Esc is not taken");
  await overlay.click();
  assert.equal(overlay.key("a"), false);
  assert.equal(overlay.full.mode(), "overlay");
  assert.equal(overlay.key("Escape"), true);
  assert.deepEqual([overlay.full.mode(), ...overlay.on()], [null, ...OFF]);
});

test("leave() ends both ways and does nothing outside full screen", async () => {
  for (const api of ["standard", "webkit", "none"]) {
    const p = page(api);
    p.full.leave();
    assert.deepEqual(p.changes, [], api);
    await p.click();
    p.full.leave();
    await new Promise((done) => setImmediate(done));
    assert.deepEqual([p.full.mode(), p.changes], [null, [true, false]], api);
  }
});

test("the page has the button next to Fit all, and the stage takes no touch scroll", () => {
  const read = (name) => readFileSync(new URL(name, import.meta.url), "utf8");
  assert.match(read("./index.html"), /<button type="button" data-fit [^>]*>Fit all<\/button>\s*<button type="button" id="full-screen" [^>]*>Full screen<\/button>/);
  assert.match(read("./style.css"), /\n\.stage \{[^}]*touch-action: none/);
});
