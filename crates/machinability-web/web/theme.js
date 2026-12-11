// Light and dark theme of machinability web (CamCraftLabs#270). Original code. A plain script in
// <head>, so the theme is set before the page is drawn (no flash of the other theme). "Auto", the
// default, follows the system setting (the CSS media feature prefers-color-scheme); "Light"
// or "Dark" sets data-theme on <html> and is kept in localStorage. Every colour is a CSS variable
// in style.css; this script only picks the set. A "themechange" event tells the 3D view.
(() => {
  const KEY = "machinability-theme";
  const CHOICES = ["auto", "light", "dark"];
  const root = document.documentElement;
  const media = window.matchMedia("(prefers-color-scheme: dark)");

  function stored() {
    try {
      const v = localStorage.getItem(KEY);
      return CHOICES.includes(v) ? v : "auto";
    } catch {
      return "auto"; // storage off (a private window, for example): Auto
    }
  }
  let choice = stored();

  function apply() {
    if (choice === "auto") delete root.dataset.theme;
    else root.dataset.theme = choice;
    const effective = choice === "auto" ? (media.matches ? "dark" : "light") : choice;
    root.dataset.themeChoice = choice;
    root.dataset.themeEffective = effective;
    for (const b of document.querySelectorAll("#theme button")) b.setAttribute("aria-pressed", String(b.value === choice));
    window.dispatchEvent(new CustomEvent("themechange", { detail: { choice, effective } }));
  }

  function choose(value) {
    choice = CHOICES.includes(value) ? value : "auto";
    try {
      localStorage.setItem(KEY, choice);
    } catch {
      // Not kept; the choice still holds until the page is closed.
    }
    apply();
  }

  apply();
  media.addEventListener("change", apply);
  document.addEventListener("DOMContentLoaded", () => {
    for (const b of document.querySelectorAll("#theme button")) b.addEventListener("click", () => choose(b.value));
    apply();
  });
})();
