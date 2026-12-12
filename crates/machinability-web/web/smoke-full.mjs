// Headless-Chrome checks of CamCraftLabs#382, run by smoke.mjs on the loaded example part: the wheel
// and the full screen of full-checks.mjs on a wide screen; on a phone-sized touch screen, the full
// screen, one finger turns, two pinch, and the page never scrolls under them; and the overlay that
// stands in where the browser gives no full screen. Original code on the DevTools protocol.

import assert from "node:assert/strict";
import { STATE, cdpDriver, checkFull, checkWheelAndFull, untilState } from "./full-checks.mjs";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

export async function checkFullScreen(api, evaluate) {
  const b = cdpDriver(api, evaluate);
  const at = (width, height, mobile = false) => api.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
  await at(1280, 800);
  await sleep(300);
  const wide = await checkWheelAndFull(b);

  // A phone: touches go through the browser's own touch handling, so one that the page let through
  // would scroll it.
  await at(390, 800, true);
  await api.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 2 });
  await sleep(300);
  await evaluate(`document.getElementById("stage").scrollIntoView({ block: "center" })`);
  await sleep(300);
  const touch = (type, points) => api.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const gesture = async (steps) => {
    const before = await evaluate(STATE);
    await touch("touchStart", steps[0]);
    for (const s of steps.slice(1)) await touch("touchMove", s);
    await touch("touchEnd", []);
    await sleep(400);
    return [before, await evaluate(STATE)];
  };
  const drag = ({ x, y }) => [0, 20, 40, 60, 80].map((d) => [[x, y - d]]);
  const key = await b.middle("#view-key");
  const [k0, k1] = await gesture(drag({ x: key.x, y: Math.min(key.y, 760) }));
  assert.ok(k1.y > k0.y, `the control: a drag on the key scrolls the page: ${k0.y} to ${k1.y}`);
  // The page can glide on after the finger lifts, and the view moves with it: wait until it rests.
  for (let y = -1, i = 0; i < 50; i += 1) {
    const now = (await evaluate(STATE)).y;
    if (now === y) break;
    y = now;
    await sleep(300);
  }
  const c = await b.middle("#view");
  const [d0, d1] = await gesture(drag({ x: c.x, y: c.y + 60 }));
  assert.ok(d1.camera.elev !== d0.camera.elev && d1.camera.zoom === d0.camera.zoom, `one finger turns: ${JSON.stringify([d0.camera, d1.camera])}`);
  assert.equal(d1.y, d0.y, "one finger on the view does not scroll the page");
  const [p0, p1] = await gesture([20, 30, 40, 50, 60].map((r) => [[c.x - r, c.y + 40], [c.x + r, c.y + 40]]));
  assert.ok(Math.abs(p1.camera.zoom / p0.camera.zoom - 3) < 0.3, `two fingers pinch: zoom ${p0.camera.zoom} to ${p1.camera.zoom}, fingers three times as far apart`);
  assert.deepEqual([p1.camera.azim, p1.camera.elev, p1.y], [p0.camera.azim, p0.camera.elev, p0.y], "a pinch does not turn the part or scroll the page");
  const [b0, b1] = await gesture(drag(await b.middle("#full-screen")));
  assert.equal(b1.y, b0.y, "a drag that starts on a button of the view does not scroll the page");
  await api.send("Emulation.setTouchEmulationEnabled", { enabled: false });
  await at(390, 800);
  await sleep(300);

  // No full screen from the browser: Chrome refuses it to a click that no person made, once the last
  // real input is some seconds old. The pane then covers the window instead.
  for (let i = 0; i < 100 && (await evaluate("navigator.userActivation.isActive")); i += 1) await sleep(100);
  const s0 = await evaluate(STATE);
  await evaluate(`document.getElementById("full-screen").click()`);
  const over = await untilState(b, (s) => s.full, "the overlay");
  assert.equal(over.native, false, "the browser gave no full screen");
  checkFull(over, "overlay at 390x800");
  await b.wheel("#view-key", 120);
  await sleep(400);
  assert.equal((await evaluate(STATE)).y, over.y, "the page behind the overlay does not scroll");
  await b.esc();
  const left = await untilState(b, (s) => !s.full, "Esc leaves the overlay");
  assert.deepEqual([left.y, left.css], [s0.y, s0.css], "after the overlay the page is as before");
  await api.send("Emulation.clearDeviceMetricsOverride");
  await sleep(200);
  return (
    `${wide}\n` +
    `touch (390x800): one finger turns, a pinch zooms ${p0.camera.zoom} to ${p1.camera.zoom}, the page stays; ` +
    `overlay without the Fullscreen API: view ${s0.css.join("x")} to ${over.css.join("x")} px, Esc leaves`
  );
}

// A file that cannot be checked hides the view: the page leaves full screen, so its message shows.
// `drop`: drops such a file. Needs a loaded part; run where the result may go away.
export async function checkFullCleared(api, evaluate, drop) {
  const b = cdpDriver(api, evaluate);
  await evaluate(`document.getElementById("stage").scrollIntoView({ block: "center" })`);
  await sleep(300);
  await b.click("#full-screen");
  await untilState(b, (s) => s.full, "full screen before the drop");
  await drop();
  for (let i = 0; ; i += 1) {
    const on = await evaluate(`document.getElementById("pane").classList.contains("full") || Boolean(document.fullscreenElement) || document.documentElement.classList.contains("view-full")`);
    if (on === false) break;
    assert.ok(i < 50, "the page stays in full screen with no part to show");
    await sleep(100);
  }
  assert.match(await evaluate(`document.getElementById("status").textContent`), / is not a STEP file/);
}
