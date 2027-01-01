// The Envelope and Stock boxes of the 3D view (CamCraftLabs#276). Original code on plain WebGL 1.
// When the machine travel is set, the view can draw it as a box outline around the part, with its
// X, Y and Z sizes labelled; the part sits in the middle of it (no setup position is known). An
// axis on which the part is longer than the box is drawn in the colour of "cannot be made as
// designed". The stock size is drawn the same way. Each box has a toggle button, on when the box
// is first set. The part is measured as it lies in the file; the MACH-STOCK check also tries the part
// rotated, so an axis can be marked while the part fits when rotated.
// MACH-NEAR-TRAVEL (CamCraftLabs#278): an envelope axis that the part uses past the rule's threshold
// is drawn in the costly colour, and its label gives the share. When the part stands in the
// machine another way than in the file (a quarter round on the table, or another side up), the envelope
// box is drawn round it the same way (nearAxes, boxSize).

import { t } from "./i18n.js";

export const AXES = ["X", "Y", "Z"];
export const NAMES = { envelope: "Envelope", stock: "Stock" };
// Colours of the box lines: "cannot be made as designed" and the chosen finding (palette.js COLOURS).
const OVER = [0.835, 0.369, 0.0];
const CHOSEN = [0.941, 0.894, 0.259];
// The costly colour (palette.js COLOURS, envelope.js COSTLY): an axis MACH-NEAR-TRAVEL marks as tight.
export const TIGHT = [0.902, 0.624, 0.0];

// 13.25, 7.5, 14: at most 2 decimals, no trailing zeros.
export const short = (x) => String(Number(x.toFixed(2)));

// Per axis: true when the part is longer than the box on that axis.
export function overAxes(part, box) {
  return box.map((b, k) => part[k] > b + 1e-6);
}

// The 12 edges of a box of `size` centred on `centre`: [{a, b, axis}], axis 0, 1 or 2.
export function boxEdges(centre, size) {
  const out = [];
  for (let axis = 0; axis < 3; axis += 1) {
    const [u, v] = [0, 1, 2].filter((k) => k !== axis);
    for (const su of [-1, 1])
      for (const sv of [-1, 1]) {
        const a = [...centre];
        const b = [...centre];
        a[axis] -= size[axis] / 2;
        b[axis] += size[axis] / 2;
        for (const p of [a, b]) {
          p[u] += (su * size[u]) / 2;
          p[v] += (sv * size[v]) / 2;
        }
        out.push({ a, b, axis });
      }
  }
  return out;
}

// The label text of one axis (`axis`, an axis of the file) of a box. `near`: nearAxes() for the
// envelope, or null. With it the head names the machine axis that lies along the file axis, and a
// tight axis gives what the rule measured on it: the part on X and Y; on Z the part, the
// workholding and the tool together, since the share counts all three. When the part
// stands another way than in the file, the envelope head says "(rotated)": its letter is the machine axis, while the Stock box
// keeps the file's letters, so the two boxes can name the same edge with different letters.
export function labelText(name, axis, size, part, near = null) {
  const m = near ? near.axis[axis] : axis;
  const head = name === "stock" ? t("Stock {axis}", { axis: AXES[axis] }) : near?.turned ? t("{axis} (rotated)", { axis: AXES[m] }) : AXES[m];
  const pct = () => `${Math.round(near.share[axis] * 100)}%`;
  const values = { head, size: short(size[axis]), part: short(part[axis]) };
  if (part[axis] > size[axis] + 1e-6) return t("{head} {size} mm, part {part}", values);
  if (near?.tight[axis] && m === 2) return t("{head} {size} mm, part {part} + workholding + tool = {used} ({share})", { ...values, used: short(near.used[axis]), share: pct() });
  if (near?.tight[axis]) return t("{head} {size} mm, part {part} ({share})", { ...values, part: short(near.used[axis]), share: pct() });
  return `${head} ${values.size} mm`;
}

// The analysis's MACH-NEAR-TRAVEL envelope (src/near.rs) on the axes of the file, or null without
// one: per file axis, the machine axis along it (`axis`), the travel (`size`), whether it is tight,
// its share and what the share measured (`used`: the part, or on Z part + workholding + tool).
// `envelope.axes` has the axis of the file along the machine X, Y and Z: when the rule rotated the part a
// quarter on the table, machine X lies along the file's Y, and with the right side up (CamCraftLabs#1642)
// machine Z along its X. The envelope box is drawn that way, so every share sits next to its own travel.
export function nearAxes(envelope) {
  if (!envelope) return null;
  const axis = [0, 1, 2].map((k) => envelope.axes.indexOf(k));
  return {
    turned: axis.some((m, k) => m !== k),
    axis,
    size: axis.map((m) => envelope.travel[m]),
    tight: axis.map((m) => Boolean(envelope.tight[m])),
    share: axis.map((m) => envelope.share[m]),
    used: axis.map((m) => (m === 2 ? envelope.z_used : envelope.part[m])),
  };
}

// The box size of `name` on the file's axes: the envelope as the part stands in the machine (nearAxes),
// any other box as given.
export function boxSize(name, size, near) {
  if (!size) return null;
  return name === "envelope" && near ? near.axis.map((m) => size[m]) : size;
}

const VS = `
attribute vec3 p; attribute vec3 c;
uniform mat4 mvp;
varying vec3 vc;
void main() { gl_Position = mvp * vec4(p, 1.0); vc = c; }`;
const FS = `
precision mediump float;
varying vec3 vc;
void main() { gl_FragColor = vec4(vc, 1.0); }`;

function shader(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader");
  return s;
}

// "#3a5bd7" -> [r, g, b] in 0..1; anything else -> `fallback`.
function rgb(text, fallback) {
  const m = /^#([0-9a-f]{6})$/i.exec(text.trim());
  if (!m) return fallback;
  const n = Number.parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((x) => x / 255);
}

// gl: the view's context; canvas: its canvas; ui: {labels, toolbar, envelope, stock} elements
// (the toggle buttons may be missing). onChange() redraws the view.
export function createBoxes(gl, canvas, ui, onChange) {
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl, gl.VERTEX_SHADER, VS));
  gl.attachShader(prog, shader(gl, gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) ?? "link");
  const loc = { p: gl.getAttribLocation(prog, "p"), c: gl.getAttribLocation(prog, "c") };
  const mvpLoc = gl.getUniformLocation(prog, "mvp");
  const buf = { p: gl.createBuffer(), c: gl.createBuffer() };

  const boxes = { envelope: null, stock: null }; // {size, shown} or null
  let part = { centre: [0, 0, 0], size: [0, 0, 0] };
  let chosen = null; // the box of the chosen finding
  let near = null; // {tight, share} of the envelope (nearAxes) or null

  for (const name of Object.keys(NAMES)) {
    ui[name]?.addEventListener("click", () => {
      if (!boxes[name]) return;
      boxes[name].shown = !boxes[name].shown;
      update();
    });
  }

  function update() {
    let any = false;
    for (const [name, box] of Object.entries(boxes)) {
      const b = ui[name];
      if (b) {
        b.hidden = !box;
        b.setAttribute("aria-pressed", String(Boolean(box?.shown)));
      }
      any ||= Boolean(box);
    }
    if (ui.toolbar) ui.toolbar.hidden = !any;
    onChange();
  }

  // The part's bounding box, and the box sizes in mm ([x, y, z] or null). A box keeps its toggle
  // while it stays set; a box that is newly set is shown.
  function set(lo, hi, sizes) {
    near = sizes.near ?? null;
    part = { centre: lo.map((x, k) => (x + hi[k]) / 2), size: lo.map((x, k) => hi[k] - x) };
    for (const name of Object.keys(boxes)) {
      const size = boxSize(name, sizes[name] ?? null, near);
      boxes[name] = size ? { size, shown: boxes[name]?.shown ?? true } : null;
    }
    if (chosen && !boxes[chosen]) chosen = null;
    update();
  }

  // The box of a finding's rule (MACH-TRAVEL: the envelope, MACH-STOCK: the stock) is shown and
  // marked; any other rule (or none) drops the mark.
  function choose(rule) {
    chosen = { "MACH-TRAVEL": "envelope", "MACH-NEAR-TRAVEL": "envelope", "MACH-STOCK": "stock" }[rule] ?? null;
    if (chosen && boxes[chosen]) boxes[chosen].shown = true;
    update();
  }

  const shownBoxes = () => Object.entries(boxes).filter(([, b]) => b?.shown);

  // The diagonal of the largest shown box, so that the camera can frame it (0: none).
  function extent() {
    return Math.max(0, ...shownBoxes().map(([, b]) => Math.hypot(...b.size)));
  }

  function project(mvp, p, w, h) {
    const c = [0, 1, 2, 3].map((i) => mvp[i] * p[0] + mvp[4 + i] * p[1] + mvp[8 + i] * p[2] + mvp[12 + i]);
    if (c[3] <= 1e-9) return null;
    return [((c[0] / c[3] + 1) / 2) * w, ((1 - c[1] / c[3]) / 2) * h];
  }

  // Draws the shown boxes with `mvp` and places their labels (w, h: the canvas size in CSS px).
  function draw(mvp, w, h) {
    const style = getComputedStyle(canvas);
    const base = {
      envelope: rgb(style.getPropertyValue("--box-envelope"), [0.25, 0.25, 0.25]),
      stock: rgb(style.getPropertyValue("--box-stock"), [0.16, 0.36, 0.84]),
    };
    const pos = [];
    const col = [];
    const labels = [];
    const over = [];
    const tightAxes = [];
    for (const [name, box] of shownBoxes()) {
      const o = overAxes(part.size, box.size);
      o.forEach((x, k) => x && over.push(`${name}:${AXES[k]}`));
      const tight = [0, 1, 2].map((k) => name === "envelope" && Boolean(near?.tight[k]) && !o[k]);
      tight.forEach((x, k) => x && tightAxes.push(AXES[near.axis[k]]));
      for (const e of boxEdges(part.centre, box.size)) {
        const c = o[e.axis] ? OVER : tight[e.axis] ? TIGHT : chosen === name ? CHOSEN : base[name];
        pos.push(...e.a, ...e.b);
        col.push(...c, ...c);
      }
      const lo = part.centre.map((x, k) => x - box.size[k] / 2);
      const hi = part.centre.map((x, k) => x + box.size[k] / 2);
      const mids = [
        [part.centre[0], lo[1], lo[2]],
        [hi[0], part.centre[1], lo[2]],
        [lo[0], lo[1], part.centre[2]],
      ];
      mids.forEach((p, k) =>
        labels.push({ at: project(mvp, p, w, h), text: labelText(name, k, box.size, part.size, name === "envelope" ? near : null), over: o[k], tight: tight[k], name }),
      );
    }
    const count = pos.length / 3;
    if (count) {
      gl.useProgram(prog);
      gl.uniformMatrix4fv(mvpLoc, false, mvp);
      gl.bindBuffer(gl.ARRAY_BUFFER, buf.p);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(pos), gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(loc.p);
      gl.vertexAttribPointer(loc.p, 3, gl.FLOAT, false, 0, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, buf.c);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(col), gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(loc.c);
      gl.vertexAttribPointer(loc.c, 3, gl.FLOAT, false, 0, 0);
      gl.disable(gl.BLEND);
      gl.drawArrays(gl.LINES, 0, count);
      gl.disableVertexAttribArray(loc.c);
    }
    if (ui.labels) {
      ui.labels.replaceChildren(
        ...labels
          .filter((l) => l.at)
          .map((l) => {
            const s = document.createElement("span");
            s.className = `box-label ${l.name}${l.over ? " over" : l.tight ? " tight" : ""}`;
            s.textContent = l.text;
            s.style.left = `${l.at[0].toFixed(1)}px`;
            s.style.top = `${l.at[1].toFixed(1)}px`;
            return s;
          }),
      );
    }
    // For the smoke test: the boxes drawn, their line vertices, the axes the part is over, the mark.
    canvas.dataset.boxes = shownBoxes().map(([n]) => n).join(" ");
    canvas.dataset.boxLines = String(count);
    canvas.dataset.boxOver = over.join(" ");
    canvas.dataset.boxTight = tightAxes.join(" ");
    canvas.dataset.boxChosen = chosen && boxes[chosen]?.shown ? chosen : "";
  }

  update();
  return { set, choose, extent, draw };
}
