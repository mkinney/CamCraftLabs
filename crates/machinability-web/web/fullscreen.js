// The "Full screen" button of the 3D view (CamCraftLabs#382). Original code on the standard
// Fullscreen API, with Safari's older webkit names. The pane (the finding filters, the view with its
// buttons, and the key) fills the screen; Esc or the button leaves. Where the API is missing (Safari
// on iPhone) or the browser refuses, the pane fills the window instead (an overlay), with the same
// button and Esc. Both ways set the class `full` on the pane, and style.css lays it out from that.

import { live, t } from "./i18n.js";

// pane: the element that fills the screen; button: the toggle; onChange(on): after the layout
// changed, to size the canvas. Returns {leave, mode}; mode(): "native", "overlay" or null.
export function createFullScreen(pane, button, onChange, doc = document, win = window) {
  const root = doc.documentElement;
  const request = pane.requestFullscreen ?? pane.webkitRequestFullscreen;
  const exit = doc.exitFullscreen ?? doc.webkitExitFullscreen;
  const native = () => (doc.fullscreenElement ?? doc.webkitFullscreenElement ?? null) === pane;
  let mode = null;
  let asking = false; // the browser was asked for full screen and has not answered
  let scroll = [0, 0]; // where the page was; the pane leaves the page's flow, so the page may jump

  const label = () => {
    button.textContent = mode ? t("Exit full screen") : t("Full screen");
  };
  live(button, label);

  function show(next) {
    asking = false;
    if (mode === next) return;
    const was = mode;
    mode = next;
    pane.classList.toggle("full", mode !== null);
    root.classList.toggle("view-full", mode !== null); // the page behind does not scroll
    label();
    if (was && !mode) win.scrollTo(...scroll);
    onChange(mode !== null);
  }

  function enter() {
    if (asking) return;
    scroll = [win.scrollX, win.scrollY];
    if (!request) return show("overlay");
    asking = true;
    // A refusal is a rejected promise, or (older Safari) only an error event.
    try {
      request.call(pane)?.catch?.(refused);
    } catch {
      refused();
    }
  }
  function refused() {
    if (asking) show("overlay");
  }
  function leave() {
    if (mode === "overlay") show(null);
    else if (native()) exit.call(doc)?.catch?.(() => {});
  }

  button.addEventListener("click", () => (mode ? leave() : enter()));
  for (const prefix of ["", "webkit"]) {
    // Also the way out when the browser takes Esc itself, as a desktop browser does.
    doc.addEventListener(`${prefix}fullscreenchange`, () => {
      if (native()) show("native");
      else if (mode === "native") show(null);
    });
    doc.addEventListener(`${prefix}fullscreenerror`, refused);
  }
  // Esc in the overlay, and in full screen where the key reaches the page (headless Chrome).
  doc.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && mode) {
      e.preventDefault();
      leave();
    }
  });
  return { leave, mode: () => mode };
}
