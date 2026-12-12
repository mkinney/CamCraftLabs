// Headless-browser checks of the 3D view buttons (CamCraftLabs#272), run by smoke.mjs on the loaded
// example part. Each toggle changes what is drawn, checked on the pixels of the canvas: the edges,
// the other faces solid / see-through / hidden, and the finding colours. Choosing a finding turns
// and zooms the camera, Fit all and double-click go back, the standard views look from their side
// (a second click or Shift for the back side), the choices stay while findings are picked, and the
// buttons sit over the view on wide and narrow screens. Original code on the DevTools protocol.

import assert from "node:assert/strict";

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

// The picture is compared by a signature: the mean colour and alpha of each cell of a GRID x GRID
// grid, and "the same" and "changed" by the mean difference of the signatures (0 to 255), so a
// pixel or two of a line drawn differently does not count. One limit: under SAME is the same
// picture, over it a changed one. Two draws of one state differ by 0 (software WebGL, locally and
// in CI). The cells of the 64 x 64 grid split those of a 32 x 32 one in four, so no difference
// can be smaller on it than on the coarser grid, and a local change keeps more of its size; the
// smallest change checked by it is a toggle of the edges or the finding colours (about 1.5).
const GRID = 64;
const SAME = 0.1;
const CHANGED = SAME;
// The standard views turn the whole picture, so they are checked by the share of pixels that
// differ from the view before: over 1 % (the smallest, Top to Bottom, is about 6 %; two draws of
// one state: 0). The camera angles of each view are checked apart.
const MOVED = 0.01;
function differ(a, b) {
  let s = 0;
  for (let i = 0; i < a.sig.length; i++) s += Math.abs(a.sig[i] - b.sig[i]);
  return s / a.sig.length;
}

// Runs `action` in the page, then redraws the view and reads its pixels with gl.readPixels at once
// (view.js canvas.readPixels), from the buffer just drawn. The colours are premultiplied by alpha:
// the classes below look at opaque pixels (alpha > 200), where that changes little. Pixel classes:
// light (the edges on the dark view, --view-edge #e4e7eb), dark (the edges on Solid faces and on
// coloured faces, --view-edge-solid #2a2d33), red (an edge colour the test sets), yellow (the
// chosen finding, also behind a see-through face), finding colours (any other saturated pixel: the
// theme's --sev-unsafe, --sev-will-fail, --sev-costly and --sev-note, shaded to no less than 0.8
// of them, all differ by more than 50 between their highest and lowest channel; grey and the edges
// by under 20), drawn (any alpha) and opaque. No face is light or dark: grey faces are at most
// #bdc2cc and shade down to 0.65 of it (palette.js FLOOR_BASE).
const SNAP = (action = "") => `(() => {
  ${action};
  const c = document.getElementById("view");
  const o = c.readPixels();
  const d = o.data;
  const n = { drawn: 0, opaque: 0, dark: 0, light: 0, red: 0, yellow: 0, kind: 0, sig: new Array(${GRID * GRID * 4}).fill(0) };
  for (let i = 0; i < d.length; i += 4) {
    const r = d[i], g = d[i + 1], b = d[i + 2], a = d[i + 3];
    const px = (i / 4) % o.width, py = Math.floor(i / 4 / o.width);
    const cell = (Math.floor((py * ${GRID}) / o.height) * ${GRID} + Math.floor((px * ${GRID}) / o.width)) * 4;
    n.sig[cell] += r * a / 255; n.sig[cell + 1] += g * a / 255; n.sig[cell + 2] += b * a / 255; n.sig[cell + 3] += a;
    if (!a) continue;
    n.drawn += 1;
    if (a === 255) n.opaque += 1;
    if (a > 200 && Math.max(r, g, b) < 56) n.dark += 1;
    if (a > 200 && Math.min(r, g, b) > 200) n.light += 1;
    if (a > 200 && r > 240 && g < 16 && b < 16) n.red += 1;
    const yellow = r > 120 && g > 110 && r - b > 60 && Math.abs(r - g) < 45;
    if (yellow) n.yellow += 1;
    else if (a > 200 && Math.max(r, g, b) - Math.min(r, g, b) > 50) n.kind += 1;
  }
  const area = (o.width * o.height) / ${GRID * GRID};
  n.sig = n.sig.map((x) => x / area);
  // The share of pixels that differ (by more than 24 in a channel) from the snap before.
  const prev = window.viewSnap;
  window.viewSnap = d;
  if (prev && prev.length === d.length) {
    let moved = 0;
    for (let i = 0; i < d.length; i += 4)
      if (Math.abs(d[i] - prev[i]) > 24 || Math.abs(d[i + 1] - prev[i + 1]) > 24 || Math.abs(d[i + 2] - prev[i + 2]) > 24 || Math.abs(d[i + 3] - prev[i + 3]) > 24) moved += 1;
    n.moved = moved / (d.length / 4);
  }
  const bar = document.getElementById("viewbar");
  const pressed = [...bar.querySelectorAll("button")].filter((b) => b.getAttribute("aria-pressed") === "true").map((b) => b.textContent);
  return { ...n, camera: JSON.parse(c.dataset.camera), edges: Number(c.dataset.edges), markedEdges: Number(c.dataset.markedEdges), others: c.dataset.others,
    selected: Number(c.dataset.selected), pressed, glError: Number(c.dataset.glError) };
})()`;
const click = (selector, shift = false) =>
  `document.querySelector(${JSON.stringify(selector)}).dispatchEvent(new MouseEvent("click", { bubbles: true, shiftKey: ${shift} }))`;
const near = (a, b, what) => assert.ok(Math.abs(a - b) < 0.002, `${what}: ${a} vs ${b}`);

// The buttons are inside the canvas box (over the view) and the canvas is still in the viewport.
const OVER = `(() => {
  const v = document.getElementById("view").getBoundingClientRect();
  const b = document.getElementById("viewbar").getBoundingClientRect();
  return { inside: b.top >= v.top && b.left >= v.left && b.right <= v.right + 0.5 && b.bottom < v.bottom - 40, height: v.height };
})()`;

export async function checkView(api, evaluate) {
  const snap = (action) => evaluate(SNAP(action));
  await api.send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  await evaluate(`document.getElementById("workspace").scrollIntoView()`);
  const out = {};

  // The start: edges on, others see-through, colours on, nothing chosen, the first camera.
  const DBL = `document.getElementById("view").dispatchEvent(new MouseEvent("dblclick", { bubbles: true }))`;
  const s0 = await snap(click("#clear") + ";" + DBL);
  near(s0.camera.azim, -0.6, "first camera azim");
  // The noise: the same picture drawn twice more.
  const again = [await snap(), await snap()];
  const diffs = { noise: Math.max(...again.map((s) => differ(s, s0))) };
  // The pixels that differ between two draws of one state.
  const moved = { noise: Math.max(...again.map((s) => s.moved)) };
  assert.ok(moved.noise < MOVED / 10, `drawn again: ${moved.noise} of the pixels differ`);
  const same = (a, b, what) => {
    const d = differ(a, b);
    assert.ok(d < SAME, `${what}: the same picture (difference ${d.toFixed(3)})`);
  };
  const changed = (a, b, what) => {
    const d = differ(a, b);
    diffs[what] = Math.round(d * 100) / 100;
    assert.ok(d > CHANGED, `${what}: the picture changes (difference ${d.toFixed(3)}; so far ${JSON.stringify(diffs)})`);
  };
  same(again[0], s0, "drawn again");
  same(again[1], s0, "drawn again");
  assert.deepEqual(s0.pressed, ["Edges", "See-through", "Finding colours"], "the default buttons");
  assert.ok(s0.edges > 12 && s0.light > 200, `the edges are drawn light on the dark view: ${s0.edges} edges, ${s0.light} light pixels`);
  assert.equal(s0.glError, 0);
  out.edges = s0.edges;

  // Edges off and on again.
  const noEdges = await snap(click('#viewbar [data-toggle="edges"]'));
  assert.equal(noEdges.edges, 0);
  assert.ok(noEdges.light < s0.light / 2, `edges off: ${noEdges.light} light pixels, ${s0.light} with edges`);
  // The edges of the coloured finding faces are dark on their colour, in See-through mode too.
  assert.ok(s0.markedEdges > 0 && s0.dark > 20, `dark edges on the coloured faces: ${s0.markedEdges} edges, ${s0.dark} dark pixels`);
  assert.ok(noEdges.dark < s0.dark / 10, `edges off: ${noEdges.dark} dark pixels, ${s0.dark} with edges`);
  assert.ok(noEdges.drawn > s0.drawn * 0.98, `edges off keeps the see-through faces: ${noEdges.drawn} of ${s0.drawn} pixels`);
  changed(noEdges, s0, "edges off");
  const edgesBack = await snap(click('#viewbar [data-toggle="edges"]'));
  same(edgesBack, s0, "edges on again");

  // Other faces: solid covers more than see-through; hidden draws less (the edges and finding faces).
  const solid = await snap(click('#viewbar [data-others="solid"]'));
  assert.equal(solid.others, "solid");
  assert.ok(solid.opaque > s0.opaque, `solid: ${solid.opaque} opaque pixels, see-through ${s0.opaque}`);
  // On Solid grey faces the edges turn dark, so they still show (light edges would not).
  assert.ok(solid.dark > 200 && solid.light < s0.light / 2, `solid: dark edges, ${solid.dark} dark and ${solid.light} light pixels`);
  changed(solid, s0, "solid");
  const hidden = await snap(click('#viewbar [data-others="hidden"]'));
  assert.ok(hidden.drawn < s0.drawn && hidden.light > 200, `hidden: ${hidden.drawn} pixels drawn, see-through ${s0.drawn}`);
  changed(hidden, s0, "hidden");
  const see = await snap(click('#viewbar [data-others="see-through"]'));
  same(see, s0, "see-through again");
  out.pixels = { seeThrough: s0.drawn, solidOpaque: solid.opaque, hidden: hidden.drawn };

  // Choosing a finding turns and zooms the camera to it and marks it yellow.
  const chosen = await snap(click("#findings > li"));
  assert.ok(chosen.selected > 0 && chosen.yellow > 0, `the finding is yellow: ${JSON.stringify(chosen)}`);
  assert.notDeepEqual(chosen.camera, s0.camera, "choosing a finding moves the camera");
  assert.ok(chosen.camera.radius <= s0.camera.radius, `it zooms in: ${chosen.camera.radius} of ${s0.camera.radius}`);
  changed(chosen, s0, "zoom to a finding");
  const second = await snap(click("#findings > li:nth-child(2)"));
  assert.notDeepEqual(second.camera, chosen.camera, "another finding moves the camera again");
  out.zoom = { part: s0.camera.radius, first: chosen.camera.radius };

  // Fit all: the whole part again, from the same side, the finding still chosen.
  const fit = await snap(click("#viewbar [data-fit]"));
  assert.deepEqual([fit.camera.radius, fit.camera.target, fit.camera.zoom], [s0.camera.radius, s0.camera.target, 1], "Fit all");
  assert.deepEqual([fit.camera.azim, fit.camera.elev], [second.camera.azim, second.camera.elev], "Fit all keeps the side");
  assert.ok(fit.selected > 0);
  changed(fit, second, "Fit all");

  // Double-click resets the camera; the finding stays chosen.
  const reset = await snap(click('#viewbar [data-view="top"]') + ";" + DBL);
  assert.deepEqual(reset.camera, s0.camera, "double-click gives the first camera");
  assert.ok(reset.selected > 0 && reset.yellow > 0);

  // Finding colours off: only the chosen finding keeps its colour (yellow).
  assert.ok(reset.kind > 0, `the other findings show their colours: ${reset.kind} pixels`);
  const plain = await snap(click('#viewbar [data-toggle="colours"]'));
  assert.ok(plain.kind < reset.kind / 20 + 5, `colours off: ${plain.kind} finding-colour pixels, ${reset.kind} with colours`);
  assert.ok(plain.yellow > 0, "the chosen finding stays yellow");
  assert.ok(plain.markedEdges > 0 && plain.markedEdges < reset.markedEdges, `colours off: dark edges on the chosen finding only, ${plain.markedEdges} of ${reset.markedEdges}`);
  assert.ok(plain.dark > 0, `the edges of the chosen yellow faces are dark: ${plain.dark} dark pixels`);
  changed(plain, reset, "colours off");
  same(await snap(click('#viewbar [data-toggle="colours"]')), reset, "colours on again");

  // Standard views; a second click or Shift gives the back side; choosing a finding drops the mark.
  const views = [];
  let before = reset;
  // The last column: whether the picture must change. The example (undercut.step) and its
  // findings are symmetric under the half turn about Z from Iso to Iso back: there every pixel
  // stays within 4 of 255 (only the light differs), so no picture can tell those two apart, and
  // that step is checked by its camera angles alone.
  for (const [sel, shift, label, azim, elev, differs] of [
    ['[data-view="top"]', false, "Top", 0, Math.PI / 2, true],
    ['[data-view="top"]', false, "Bottom", 0, -Math.PI / 2, true],
    ['[data-view="front"]', true, "Back", Math.PI, 0, true],
    ['[data-view="right"]', false, "Right", Math.PI / 2, 0, true],
    ['[data-view="iso"]', false, "Iso", Math.PI / 4, Math.atan(1 / Math.SQRT2), true],
    ['[data-view="iso"]', false, "Iso back", (-3 * Math.PI) / 4, Math.atan(1 / Math.SQRT2), false],
  ]) {
    const s = await snap(click(`#viewbar ${sel}`, shift));
    near(s.camera.azim, azim, `${label} azim`);
    near(s.camera.elev, elev, `${label} elev`);
    assert.equal(s.camera.radius, s0.camera.radius, `${label} shows the whole part`);
    assert.ok(s.pressed.includes(label), `${label} is pressed: ${s.pressed}`);
    // The picture changes: checked by the share of pixels that differ from the view before (the
    // signature difference is logged too).
    diffs[label] = Math.round(differ(s, before) * 100) / 100;
    moved[label] = Math.round(s.moved * 1000) / 1000;
    if (differs) assert.ok(s.moved > MOVED, `${label}: the picture changes (${s.moved} of the pixels; so far ${JSON.stringify(moved)})`);
    before = s;
    views.push(label);
  }
  const front = await evaluate(`document.querySelector('#viewbar [data-view="front"]').textContent`);
  assert.equal(front, "Front", "a view not shown has its front label");
  const picked = await snap(click("#findings > li"));
  assert.ok(!picked.pressed.some((t) => views.includes(t)), `choosing a finding drops the view mark: ${picked.pressed}`);

  // The choices stay while findings are picked: edges off and hidden, then other findings.
  await snap(click('#viewbar [data-toggle="edges"]') + ";" + click('#viewbar [data-others="hidden"]'));
  const kept = await snap(click("#findings > li:nth-child(3)") + ";" + `document.querySelector("#findings").dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }))`);
  assert.deepEqual([kept.edges, kept.others, kept.pressed], [0, "hidden", ["Hidden", "Finding colours"]], "the view choices stay");

  // With every legend kind off (#268), no finding colour is drawn; "All" brings them back.
  await snap(click("#clear") + ";" + click('#viewbar [data-toggle="edges"]') + ";" + click('#viewbar [data-others="see-through"]') + ";" + click("#viewbar [data-fit]"));
  const kinds = await evaluate(`[...document.querySelectorAll("#legend button.kind:not(:disabled)")].map((b) => b.dataset.kind)`);
  const off = await snap(kinds.map((k) => click(`#legend button[data-kind="${k}"]`)).join(";"));
  assert.equal(off.kind, 0, "every kind off: no finding colour in the view");
  const all = await snap(click("#all"));
  assert.ok(all.kind > 0 && all.pressed.join() === "Edges,See-through,Finding colours", `All: ${JSON.stringify(all.pressed)}`);

  // The theme (CamCraftLabs#270): the view is dark in both themes, so the edges stay light under
  // the Dark choice and under a dark system setting. The view takes its edge colour from the theme
  // variable whenever theme.js tells of a change: a test colour on the canvas shows at once.
  const light = await snap(DBL);
  const dark = await snap(click('#theme button[value="dark"]'));
  assert.ok(dark.light > 100, `Dark theme: the edges stay light, ${dark.light} light pixels`);
  await api.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await sleep(300);
  const system = await snap(click('#theme button[value="auto"]'));
  assert.ok(system.light > 100, `dark system theme: the edges stay light, ${system.light} light pixels`);
  await api.send("Emulation.setEmulatedMedia", { features: [] });
  await sleep(300);
  const red = await snap(`document.getElementById("view").style.setProperty("--view-edge", "#ff0000"); window.dispatchEvent(new CustomEvent("themechange"))`);
  assert.ok(red.red > 100 && red.light < light.light / 4, `the edges follow --view-edge: ${red.red} red, ${red.light} light pixels`);
  same(await snap(`document.getElementById("view").style.removeProperty("--view-edge"); window.dispatchEvent(new CustomEvent("themechange"))`), light, "theme colour again");
  out.theme = { darkEdgePixels: dark.light, testColourPixels: red.red };

  // The buttons sit over the view on a wide and on a narrow screen.
  for (const [w, h] of [[1280, 800], [390, 800]]) {
    await api.send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    const o = await evaluate(OVER);
    assert.ok(o.inside, `${w}x${h}: the buttons are over the view and leave most of it: ${JSON.stringify(o)}`);
  }
  await api.send("Emulation.clearDeviceMetricsOverride");
  await sleep(200);
  return (
    `view buttons: ${out.edges} edges drawn; pixels drawn see-through ${out.pixels.seeThrough}, solid opaque ${out.pixels.solidOpaque}, hidden ${out.pixels.hidden}; ` +
    `zoom to the first finding radius ${out.zoom.first} of ${out.zoom.part}; views ${views.join(", ")}; theme ${JSON.stringify(out.theme)}\n` +
    `view picture differences (mean of a ${GRID}x${GRID} signature, 0-255): ${JSON.stringify(diffs)}\n` +
    `view pixels that differ from the picture before (share): ${JSON.stringify(moved)}`
  );
}

// A browser without WebGL: the page loads again with getContext giving null for "webgl". The
// list still works, and the view, its buttons and the key on how to use them are hidden. Loads
// the page anew, so smoke.mjs runs it last. until(test, what): waits for the status line.
export async function checkNoWebGL(api, evaluate, url, until) {
  // The script runs in each new document only with the Page domain on.
  await api.send("Page.enable");
  const { identifier } = await api.send("Page.addScriptToEvaluateOnNewDocument", {
    source: `{ const get = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (kind, ...rest) { return /webgl/.test(kind) ? null : get.call(this, kind, ...rest); }; }`,
  });
  try {
    // A mark on the old page, so the status read below is the new page's.
    await evaluate(`window.oldPage = true`);
    await api.send("Page.navigate", { url });
    for (let i = 0; i < 200 && (await evaluate(`window.oldPage === true`)) !== false; i++) await sleep(100);
    const ready = await until((s) => s.startsWith("Ready") || s.startsWith("The reader did not load"), "loading without WebGL");
    assert.equal(ready, "Ready. Drop a STEP file or a SolidCraft design, or choose one. This browser has no WebGL, so the 3D view is off.");
    await evaluate(`document.getElementById("example").click()`);
    const done = await until((s) => /^example\.step: /.test(s) || s.startsWith("Cannot check"), "the example part without WebGL");
    assert.match(done, /^example\.step: \d+ problems? in 10 places /);
    const page = await evaluate(`(() => {
      // The key is found by its place (the list after the view block, CamCraftLabs#333), not by its id.
      const shown = (sel) => { const e = document.querySelector(sel); assert(e, sel); return !e.hidden && e.getClientRects().length > 0; };
      const assert = (x, sel) => { if (!x) throw new Error("no " + sel); };
      return { stage: shown("#stage"), viewbar: shown("#viewbar"), hint: shown("#pane-top + ul.hint"), list: shown("#findings"),
        cards: document.querySelectorAll("#findings > li").length };
    })()`);
    const { cards, ...shown } = page;
    assert.deepEqual(shown, { stage: false, viewbar: false, hint: false, list: true }, `without WebGL: ${JSON.stringify(page)}`);
    assert.ok(cards > 0, "the findings are listed without WebGL");
    return `without WebGL: ${done.split(".")[0]}; ${page.cards} cards; view, buttons and view key hidden`;
  } finally {
    await api.send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  }
}
