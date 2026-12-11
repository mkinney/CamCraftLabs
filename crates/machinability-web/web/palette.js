// The colours of the 3D view (CamCraftLabs#97, #270, #272), moved out of view.js. Original code.
// No DOM at load, so Node tests (style.test.mjs) import the shading floors.

// The colours come from the CSS variables of the theme (style.css, CamCraftLabs#270), the same
// variables as the legend: unsafe reddish purple, will fail vermillion, costly orange, note sky
// blue; the chosen finding is yellow. The edges are light on the dark view, and dark on Solid
// grey faces and on the coloured faces (CamCraftLabs#272). These are the light-theme values, used
// when a variable is missing.
export const COLOURS = {
  base: "#bdc2cc",
  unsafe: "#e08fbf",
  will_fail: "#ef7b45",
  costly: "#e69f00",
  note: "#56b4e9",
  selected: "#f0e442",
  edge: "#e4e7eb",
  edgeSolid: "#2a2d33",
};
const VARS = {
  base: "--view-face",
  unsafe: "--sev-unsafe",
  will_fail: "--sev-will-fail",
  costly: "--sev-costly",
  note: "--sev-note",
  selected: "--sev-chosen",
  edge: "--view-edge",
  edgeSolid: "--view-edge-solid",
};
export const KINDS = ["unsafe", "will_fail", "costly", "note"];

// The shading of a face runs from its floor (turned away from the light) to 1 (square to it).
// Coloured faces are never shaded darker than FLOOR_MARKED, so their colour keeps 3:1 against the
// view background (theme-test.mjs) and the dark edges keep 3:1 on them (style.test.mjs). The grey
// faces shade from FLOOR_BASE, so the dark edges keep 3:1 on Solid faces turned away from the
// light too (style.test.mjs).
export const FLOOR_MARKED = 0.8;
export const FLOOR_BASE = 0.65;

// "#rrggbb" -> [r, g, b] in 0..1; null for anything else.
function rgb(hex) {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex.trim());
  return m ? [1, 2, 3].map((i) => Number.parseInt(m[i], 16) / 255) : null;
}

// The colours of the theme now in force on `element`, as [r, g, b] in 0..1.
export function palette(element) {
  const style = getComputedStyle(element);
  const out = {};
  for (const [k, v] of Object.entries(VARS)) out[k] = rgb(style.getPropertyValue(v)) ?? rgb(COLOURS[k]);
  return out;
}
