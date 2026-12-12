// Mouse, wheel and touch on the 3D view (CamCraftLabs#382, the drag and wheel from #97). Original
// code on the standard pointer and wheel events. One pointer (mouse or finger) turns the part, two
// fingers pinch to zoom, the wheel zooms. While the pointer is over the view, also over its
// buttons, the page behind never scrolls and never zooms: the listeners are on the whole stage (the
// canvas and the buttons over it), are not passive, and stop the browser's own action. For touch the
// same is done by `touch-action: none` on the stage (style.css).

// Zoom per pixel of wheel travel. A pinch on a trackpad comes as a wheel event with ctrlKey and
// small steps, so it counts ten times. One event never zooms by more than e^MAX_STEP.
const WHEEL = 0.001;
const PINCH = 0.01;
const MAX_STEP = 0.5;
// A wheel step in lines (Firefox, deltaMode 1) or pages (deltaMode 2), in pixels.
const LINE = 16;
const PAGE = 400;

// The zoom factor of a wheel event: over 1 zooms in (the wheel turned away from the user).
export function wheelFactor(e) {
  const px = e.deltaY * (e.deltaMode === 1 ? LINE : e.deltaMode === 2 ? PAGE : 1);
  const step = -px * (e.ctrlKey ? PINCH : WHEEL);
  return Math.exp(Math.max(-MAX_STEP, Math.min(MAX_STEP, step)));
}

// stage: the element of the canvas and its buttons; canvas: where a drag starts;
// on: {turn(dx, dy) in pixels, zoom(factor)}.
export function addGestures(stage, canvas, on) {
  stage.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const f = wheelFactor(e);
      if (f !== 1) on.zoom(f);
    },
    { passive: false },
  );

  const down = new Map(); // pointer id -> [x, y], in the order they came down
  const spread = () => {
    const [a, b] = [...down.values()];
    return Math.hypot(a[0] - b[0], a[1] - b[1]);
  };
  canvas.addEventListener("pointerdown", (e) => {
    down.set(e.pointerId, [e.clientX, e.clientY]);
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    const last = down.get(e.pointerId);
    if (!last) return;
    const before = down.size > 1 ? spread() : 0;
    down.set(e.pointerId, [e.clientX, e.clientY]);
    if (down.size === 1) on.turn(e.clientX - last[0], e.clientY - last[1]);
    else {
      // The first two fingers count; a third one changes nothing.
      const after = spread();
      if (before > 0 && after > 0 && after !== before) on.zoom(after / before);
    }
  });
  for (const kind of ["pointerup", "pointercancel"]) canvas.addEventListener(kind, (e) => down.delete(e.pointerId));

  // Safari sends a trackpad pinch as its own gesture events, not as a wheel with ctrlKey. On a
  // touch screen it sends them beside the pointer events, which then do the zooming.
  let scale = 1;
  for (const kind of ["gesturestart", "gesturechange", "gestureend"])
    stage.addEventListener(
      kind,
      (e) => {
        e.preventDefault();
        if (kind === "gesturechange" && down.size === 0 && e.scale > 0) on.zoom(e.scale / scale);
        scale = kind === "gesturechange" && e.scale > 0 ? e.scale : 1;
      },
      { passive: false },
    );
}
