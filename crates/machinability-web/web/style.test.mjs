// Tests of style.css after the merge of the theme (CamCraftLabs#270) with the machine picker and
// the view boxes (CamCraftLabs#276): every colour is a theme variable, the only dark block is the
// variable set, and the box lines and labels on the 3D view keep their contrast in both sets.
// Contrast after WCAG 2.x (relative luminance). Original code; Node 20 or later, no packages.
// Usage: node --test crates/machinability-web/web/style.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { FLOOR_BASE, FLOOR_MARKED } from "./palette.js";

const css = readFileSync(new URL("./style.css", import.meta.url), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");

// The variable sets: the light :root set, the dark set under the media query, the Dark choice.
function sets() {
  const light = /(?:^|\n):root \{([^}]*)\}/.exec(css);
  const dark = /:root\[data-theme="dark"\] \{([^}]*)\}/.exec(css);
  assert.ok(light && dark, "the light and the dark variable sets");
  const vars = (body) => Object.fromEntries([...body.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
  const l = vars(light[1]);
  return { light: l, dark: { ...l, ...vars(dark[1]) }, rest: css.replace(light[0], "").replace(dark[0], "") };
}

const rgb = (hex) => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));
const lum = (c) => {
  const [r, g, b] = c.map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a, b) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
// A colour `rgba(r, g, b, a)` over an opaque backdrop.
const over = (rgba, under) => {
  const m = /rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\)/.exec(rgba);
  assert.ok(m, `rgba colour: ${rgba}`);
  const a = Number(m[4]);
  return [1, 2, 3].map((k, i) => Number(m[k]) * a + under[i] * (1 - a));
};

test("outside the variable sets, style.css has no fixed colour and no dark block of its own", () => {
  const { rest } = sets();
  // The dark set under the media query is the only prefers-color-scheme block.
  assert.equal([...rest.matchAll(/prefers-color-scheme/g)].length, 1, "one prefers-color-scheme block");
  const darkBlock = /@media \(prefers-color-scheme: dark\) \{\s*:root:not\(\[data-theme="light"\]\) \{[^}]*\}\s*\}/;
  assert.match(rest, darkBlock, "the media block holds only the variable set");
  // The attribute selectors that map white-paper drawings (#ffffff, #222222, #555555) are not colours.
  const body = rest.replace(darkBlock, "").replace(/\[(fill|stroke)="#[0-9a-f]{6}"\]/gi, "");
  const fixed = body.match(/#[0-9a-f]{3,8}\b(?![\w-])|rgba?\(/gi) ?? [];
  assert.deepEqual(fixed, [], "every colour is a var()");
});

test("the sources box of a finding card keeps 4.5:1 for its text and links in both themes", () => {
  for (const [name, v] of Object.entries(sets())) {
    if (name === "rest") continue;
    for (const k of ["--muted", "--link"]) {
      const r = ratio(rgb(v[k]), rgb(v["--panel"]));
      assert.ok(r >= 4.5, `${name}: ${k} on --panel ${r.toFixed(2)}`);
    }
  }
  assert.match(sets().rest, /\.finding details\.sources \{[^}]*background: var\(--panel\)/);
});

test("the Envelope and Stock boxes and their labels keep contrast on the view in both themes", () => {
  for (const [name, v] of Object.entries(sets())) {
    if (name === "rest") continue;
    for (const k of ["--box-envelope", "--box-stock", "--box-over", "--box-label-bg", "--view-bg"]) assert.ok(v[k], `${name}: ${k}`);
    const view = rgb(v["--view-bg"]);
    // Box lines on the view: 3:1 (non-text, WCAG 1.4.11); boxes.js reads them as #rrggbb.
    for (const k of ["--box-envelope", "--box-stock"]) {
      assert.match(v[k], /^#[0-9a-f]{6}$/i, `${name}: ${k} is #rrggbb for boxes.js`);
      assert.ok(ratio(rgb(v[k]), view) >= 3, `${name}: ${k} on the view ${ratio(rgb(v[k]), view).toFixed(2)}`);
    }
    // Label text on its own backdrop over the view: 4.5:1 (WCAG 1.4.3).
    const back = over(v["--box-label-bg"], view);
    for (const k of ["--box-envelope", "--box-stock", "--box-over"]) {
      const r = ratio(rgb(v[k]), back);
      assert.ok(r >= 4.5, `${name}: label ${k} ${r.toFixed(2)}`);
    }
  }
});

test("the part's edges keep 3:1 on the view and on Solid faces in both themes (CamCraftLabs#272)", () => {
  for (const [name, v] of Object.entries(sets())) {
    if (name === "rest") continue;
    // view.js reads them as #rrggbb; --view-edge on the dark view (faces see-through or hidden),
    // --view-edge-solid on Solid grey faces lit full on (non-text, WCAG 1.4.11).
    for (const k of ["--view-edge", "--view-edge-solid", "--view-face"]) assert.match(v[k] ?? "", /^#[0-9a-f]{6}$/i, `${name}: ${k} is #rrggbb`);
    const onView = ratio(rgb(v["--view-edge"]), rgb(v["--view-bg"]));
    assert.ok(onView >= 3, `${name}: --view-edge on the view ${onView.toFixed(2)}`);
    const onFace = ratio(rgb(v["--view-edge-solid"]), rgb(v["--view-face"]));
    assert.ok(onFace >= 3, `${name}: --view-edge-solid on --view-face ${onFace.toFixed(2)}`);
  }
});

// A colour shaded by the view (view.js: the colour times the light, floor to 1).
const shade = (c, f) => c.map((x) => Math.round(x * f));

test("the dark edges keep 3:1 on the shaded faces: grey Solid faces and the coloured finding faces", () => {
  for (const [name, v] of Object.entries(sets())) {
    if (name === "rest") continue;
    const edge = rgb(v["--view-edge-solid"]);
    // Solid grey faces turned away from the light are shaded to FLOOR_BASE.
    for (const f of [FLOOR_BASE, 1]) {
      const r = ratio(edge, shade(rgb(v["--view-face"]), f));
      assert.ok(r >= 3, `${name}: --view-edge-solid on --view-face shaded ${f}: ${r.toFixed(2)}`);
    }
    // The edges of a coloured face are dark in every mode (view.js edgeMarks), on the colour of
    // each kind and on the chosen yellow, shaded down to FLOOR_MARKED.
    for (const k of ["--sev-unsafe", "--sev-will-fail", "--sev-costly", "--sev-note", "--sev-chosen"]) {
      assert.match(v[k] ?? "", /^#[0-9a-f]{6}$/i, `${name}: ${k} is #rrggbb`);
      for (const f of [FLOOR_MARKED, 1]) {
        const r = ratio(edge, shade(rgb(v[k]), f));
        assert.ok(r >= 3, `${name}: --view-edge-solid on ${k} shaded ${f}: ${r.toFixed(2)}`);
      }
    }
  }
  // The light edges would not do on the chosen yellow: the reason the edges of coloured faces are dark.
  const { light } = sets();
  assert.ok(ratio(rgb(light["--view-edge"]), shade(rgb(light["--sev-chosen"]), FLOOR_MARKED)) < 3);
});
