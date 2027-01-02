// The buttons over the 3D view of machinability web (CamCraftLabs#272). Original code. Edges on or
// off; other faces solid, see-through or hidden (wireframe); finding colours on or off; Fit all;
// and the standard views, where a second click or a Shift-click gives the back side. The choices
// are kept while the user picks findings; a new part keeps them too.

import { VIEWS } from "./camera.js";
import { live, t } from "./i18n.js";
import { DEFAULT_OPTIONS } from "./view.js";

// bar: the toolbar element (index.html #viewbar); view: the 3D view (view.js createView).
export function createViewBar(bar, view) {
  const opts = { ...DEFAULT_OPTIONS };
  const q = (sel) => [...bar.querySelectorAll(sel)];
  const press = (b, on) => b.setAttribute("aria-pressed", String(on));

  function apply() {
    for (const b of q("button[data-toggle]")) press(b, opts[b.dataset.toggle]);
    for (const b of q("button[data-others]")) press(b, b.dataset.others === opts.others);
    view.setOptions(opts);
  }
  for (const b of q("button[data-toggle]"))
    b.addEventListener("click", () => {
      opts[b.dataset.toggle] = !opts[b.dataset.toggle];
      apply();
    });
  for (const b of q("button[data-others]"))
    b.addEventListener("click", () => {
      opts.others = b.dataset.others;
      apply();
    });

  // The standard view shown now ({name, back}), or null once the view moved.
  let current = null;
  function name() {
    for (const b of q("button[data-view]")) {
      const on = current?.name === b.dataset.view;
      press(b, on);
      b.textContent = t(VIEWS[b.dataset.view][on && current.back ? 1 : 0].label);
    }
  }
  for (const b of q("button[data-view]"))
    b.addEventListener("click", (e) => {
      const standard = b.dataset.view;
      const back = e.shiftKey || (current?.name === standard && !current.back);
      view.standard(standard, back);
      current = { name: standard, back };
      name();
    });
  view.onMove(() => {
    current = null;
    name();
  });
  bar.querySelector("button[data-fit]")?.addEventListener("click", () => view.fitAll());

  apply();
  live(bar, name);
}
