// Shared Labs top bar (CamCraftLabs#427): layout idea from common site headers; our own code.
// A plain blocking script in <head>: it sets the saved theme before the page is drawn (no flash of
// the other theme), then folds the tool links where they do not fit (CamCraftLabs#1457) and wires the
// theme button and the All tools button. With no saved
// choice the page follows the system setting (prefers-color-scheme). The key is the one of
// machinability web (CamCraftLabs#270), so one choice holds on every page and that page's own
// Auto/Light/Dark group agrees with the bar.
(() => {
  const KEY = "machinability-theme";
  const root = document.documentElement;
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  root.classList.add("labs-js");

  function saved() {
    try {
      const v = localStorage.getItem(KEY);
      return v === "light" || v === "dark" ? v : "";
    } catch {
      return ""; // storage off (a private window, for example): follow the system
    }
  }
  const first = saved();
  if (first) root.dataset.theme = first;

  function shown() {
    const t = root.dataset.theme;
    if (t === "light" || t === "dark") return t;
    return media.matches ? "dark" : "light";
  }

  function label() {
    const b = document.getElementById("labs-theme");
    if (!b) return;
    const now = shown();
    const text = now === "dark" ? b.dataset.toLight : b.dataset.toDark;
    b.setAttribute("aria-label", text);
    b.setAttribute("title", text);
    b.dataset.mode = now;
  }

  function toggle() {
    const next = shown() === "dark" ? "light" : "dark";
    // The machinability page has its own group: press its button, so its state, its saved choice
    // and its 3D view follow (its script sends "themechange").
    const own = document.querySelector(`#theme button[value="${next}"]`);
    if (own) {
      own.click();
    } else {
      root.dataset.theme = next;
      try {
        localStorage.setItem(KEY, next);
      } catch {
        // Not kept; the choice still holds until the page is closed.
      }
    }
    label();
  }

  function setOpen(menu, bar, open) {
    menu.setAttribute("aria-expanded", String(open));
    bar.classList.toggle("labs-open", open);
  }

  // The links fold into the All tools button only where they need more than two lines. They are measured,
  // so a new tool, larger text or zoom needs no other number here. A bar that folded stays so until the
  // window changes: the shorter page may lose its scroll bar, and the room of that must not unfold it again.
  const LINES = 2;
  let foldedAt = 0;
  function fit(bar, menu, list) {
    if (window.innerWidth !== foldedAt) {
      list.classList.remove("labs-folded"); // the list as it stands unfolded, not drawn before the next line
      const lines = new Set([...list.querySelectorAll("a")].map((a) => Math.round(a.getBoundingClientRect().top)));
      const fold = lines.size > LINES;
      foldedAt = fold ? window.innerWidth : 0;
      if (!fold) setOpen(menu, bar, false);
      list.classList.toggle("labs-folded", fold);
      bar.classList.toggle("labs-fold", fold);
    }
  }

  // The drawing of a page from another repository (#view) ends in the window: tool_pages.css makes it no higher than
  // --labs-view-room, the room below the place where it begins. That place is measured, so nothing here depends on what
  // the page has above it. With less room than LEAST the page has to scroll, and the drawing gets no value.
  const LEAST = 0.4; // of the window's height
  const SLACK = 0.1; // so much may stay free, so that a line that comes and goes above does not resize the drawing
  const EDGE = 8; // px below the drawing, for its focus outline
  function followView(view) {
    let size = "";
    let room = 0; // 0: no value
    const pressed = new Set(); // the pointers that are down on the drawing
    let asked = false;
    // Where it begins with the page scrolled to its top, also while it sticks to the edge of the window.
    function begin() {
      const stuck = [];
      for (let e = view; e !== document.body; e = e.parentElement) {
        if (getComputedStyle(e).position === "sticky") stuck.push([e, e.style.position]);
      }
      for (const [e] of stuck) e.style.position = "static";
      const top = view.getBoundingClientRect().top + window.scrollY;
      for (const [e, own] of stuck) e.style.position = own;
      return top;
    }
    function measure() {
      asked = false;
      const height = root.clientHeight;
      const now = view.getClientRects().length ? `${window.innerWidth} ${height}` : "";
      if (pressed.size && now === size) return; // measured when the last pointer is up
      const free = now ? Math.floor(height - begin() - EDGE) : 0;
      const next = free >= LEAST * height ? free : 0;
      const fits = room > 0 && room <= next && next - room <= SLACK * height;
      if (now === size && (fits || next === room)) return;
      size = now;
      room = next;
      if (room) view.style.setProperty("--labs-view-room", `${room}px`);
      else view.style.removeProperty("--labs-view-room");
    }
    // In the next frame, not in the observer: the new height changes the sizes that it observes.
    const ask = () => {
      if (!asked) requestAnimationFrame(measure);
      asked = true;
    };
    // What changes above the drawing changes the size of something that holds both.
    const seen = new ResizeObserver(ask);
    for (let e = view.parentElement; e && e !== root; e = e.parentElement) seen.observe(e);
    window.addEventListener("resize", ask);
    view.addEventListener("pointerdown", (e) => pressed.add(e.pointerId));
    for (const end of ["pointerup", "pointercancel"]) {
      window.addEventListener(end, (e) => pressed.delete(e.pointerId) && ask(), true);
    }
  }

  function wire() {
    const bar = document.getElementById("labs-bar");
    const theme = document.getElementById("labs-theme");
    const menu = document.getElementById("labs-menu");
    if (theme) {
      theme.addEventListener("click", toggle);
      // A page with a language list writes both texts in the chosen language (page-text.js, CamCraftLabs#1704).
      new MutationObserver(label).observe(theme, { attributeFilter: ["data-to-dark", "data-to-light"] });
    }
    const list = document.getElementById("labs-tools");
    if (menu && bar && list) {
      fit(bar, menu, list);
      // In the next frame, not in the observer: folding changes the size that it observes.
      new ResizeObserver(() => requestAnimationFrame(() => fit(bar, menu, list))).observe(bar);
      menu.addEventListener("click", () => setOpen(menu, bar, menu.getAttribute("aria-expanded") !== "true"));
      bar.addEventListener("keydown", (e) => {
        if (e.key === "Escape" && menu.getAttribute("aria-expanded") === "true") {
          setOpen(menu, bar, false);
          menu.focus();
        }
      });
    }
    label();
  }

  media.addEventListener("change", label);
  window.addEventListener("themechange", label);
  // As soon as the whole bar is read (something follows it), so it is not first drawn unfolded.
  const reading = new MutationObserver(() => document.getElementById("labs-bar")?.nextSibling && start());
  function start() {
    reading.disconnect();
    document.removeEventListener("DOMContentLoaded", start);
    wire();
  }
  if (document.readyState === "loading") {
    reading.observe(document, { childList: true, subtree: true });
    document.addEventListener("DOMContentLoaded", start);
  } else start();

  function drawing() {
    const view = "labsTool" in root.dataset && document.getElementById("view");
    if (view) followView(view);
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", drawing);
  else drawing();
})();
