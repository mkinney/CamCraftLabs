// Shared Labs top bar (CamCraftLabs#427): layout idea from common site headers; our own code.
// A plain blocking script in <head>: it sets the saved theme before the page is drawn (no flash of
// the other theme), then wires the theme button and the narrow-screen Tools button. With no saved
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
    const text = `Switch to ${now === "dark" ? "light" : "dark"} theme`;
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

  function wire() {
    const bar = document.getElementById("labs-bar");
    const theme = document.getElementById("labs-theme");
    const menu = document.getElementById("labs-menu");
    if (theme) theme.addEventListener("click", toggle);
    if (menu && bar) {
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
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", wire);
  else wire();
})();
