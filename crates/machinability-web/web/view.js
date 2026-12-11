// The 3D view of machinability web (CamCraftLabs#97). Original code on plain WebGL 1, no library:
// flat-shaded triangles with a light at the eye, a colour for each face, and an orbit camera
// (drag to turn, wheel to zoom, double-click to reset). Z is up, as in the part's file. The
// Envelope and Stock boxes are drawn by boxes.js (CamCraftLabs#276).

import { createBoxes } from "./boxes.js";

// Two passes: the opaque faces (alpha 1) with depth writes, then the see-through ones blended on
// top, so marked faces inside the part (an undercut) show through the faces in front of them.
// The shading of each vertex runs from its floor `f` (a face seen edge-on) to 1 (a face seen
// square on).
const VS = `
attribute vec3 p; attribute vec3 n; attribute vec4 c; attribute float f;
uniform mat4 mvp; uniform mat4 mv;
varying vec4 vc; varying float lit;
void main() {
  gl_Position = mvp * vec4(p, 1.0);
  vec3 vn = normalize((mv * vec4(n, 0.0)).xyz);
  lit = f + (1.0 - f) * abs(vn.z);
  vc = c;
}`;
const FS = `
precision mediump float;
uniform float seeThrough;
varying vec4 vc; varying float lit;
void main() {
  if ((vc.a < 0.99) != (seeThrough > 0.5)) discard;
  gl_FragColor = vec4(vc.rgb * lit, vc.a);
}`;
const SEE_THROUGH = 0.25;

// The colours come from the CSS variables of the theme (style.css, CamCraftLabs#270), the same
// variables as the legend: unsafe reddish purple, will fail vermillion, costly orange, note sky
// blue; the chosen finding is yellow. These are the light-theme values, used when a variable is
// missing.
export const COLOURS = {
  base: "#bdc2cc",
  unsafe: "#e08fbf",
  will_fail: "#ef7b45",
  costly: "#e69f00",
  note: "#56b4e9",
  selected: "#f0e442",
};
const VARS = {
  base: "--view-face",
  unsafe: "--sev-unsafe",
  will_fail: "--sev-will-fail",
  costly: "--sev-costly",
  note: "--sev-note",
  selected: "--sev-chosen",
};
// Coloured faces are never shaded darker than this, so their colour keeps 3:1 against the view
// background (theme-test.mjs checks it); the other faces shade from FLOOR_BASE.
export const FLOOR_MARKED = 0.8;
const FLOOR_BASE = 0.45;

// "#rrggbb" -> [r, g, b] in 0..1; null for anything else.
function rgb(hex) {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex.trim());
  return m ? [1, 2, 3].map((i) => Number.parseInt(m[i], 16) / 255) : null;
}

// The colours of the theme now in force, as [r, g, b] in 0..1.
function palette(element) {
  const style = getComputedStyle(element);
  const out = {};
  for (const [k, v] of Object.entries(VARS)) out[k] = rgb(style.getPropertyValue(v)) ?? rgb(COLOURS[k]);
  return out;
}

function mul(a, b) {
  const o = new Float32Array(16);
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 4; j++) {
      let s = 0;
      for (let k = 0; k < 4; k++) s += a[k * 4 + j] * b[i * 4 + k];
      o[i * 4 + j] = s;
    }
  return o;
}
const ident = () => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
function translate(x, y, z) {
  const m = ident();
  m[12] = x;
  m[13] = y;
  m[14] = z;
  return m;
}
function rotX(t) {
  const [c, s] = [Math.cos(t), Math.sin(t)];
  return new Float32Array([1, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0, 0, 0, 1]);
}
function rotZ(t) {
  const [c, s] = [Math.cos(t), Math.sin(t)];
  return new Float32Array([c, s, 0, 0, -s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
}
function perspective(fovy, aspect, near, far) {
  const f = 1 / Math.tan(fovy / 2);
  const m = new Float32Array(16);
  m[0] = f / aspect;
  m[5] = f;
  m[10] = (far + near) / (near - far);
  m[11] = -1;
  m[14] = (2 * far * near) / (near - far);
  return m;
}

function shader(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader");
  return s;
}

// Returns null when the browser has no WebGL; the page then shows the findings without a view.
// boxUi: the label layer and toggle buttons of the Envelope and Stock boxes (boxes.js).
export function createView(canvas, boxUi = {}) {
  const gl = canvas.getContext("webgl", { antialias: true });
  if (!gl) return null;
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl, gl.VERTEX_SHADER, VS));
  gl.attachShader(prog, shader(gl, gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) ?? "link");
  const SIZE = { p: 3, n: 3, c: 4, f: 1 };
  const loc = {};
  const buf = {};
  for (const k of Object.keys(SIZE)) {
    loc[k] = gl.getAttribLocation(prog, k);
    buf[k] = gl.createBuffer();
  }
  const mvpLoc = gl.getUniformLocation(prog, "mvp");
  const mvLoc = gl.getUniformLocation(prog, "mv");
  const seeLoc = gl.getUniformLocation(prog, "seeThrough");

  let count = 0;
  let faceOf = new Int32Array(0); // the face id of each vertex
  let base = new Map(); // face id -> its kind of finding (shown kinds only)
  let chosen = null; // face ids of the chosen finding, or null
  let colours = palette(canvas);
  let centre = [0, 0, 0];
  let size = 1;
  let bounds = [
    [0, 0, 0],
    [0, 0, 0],
  ]; // the part's bounding box, lo and hi
  const cam = { azim: -0.6, elev: 0.5, zoom: 1 };
  const resetCamera = () => {
    cam.azim = -0.6;
    cam.elev = 0.5;
    cam.zoom = 1;
  };
  // Before any part, draw() stops before it needs the boxes.
  const boxes = createBoxes(gl, canvas, boxUi, () => draw());

  function draw() {
    const dpr = window.devicePixelRatio || 1;
    const w = Math.max(1, Math.round(canvas.clientWidth * dpr));
    const h = Math.max(1, Math.round(canvas.clientHeight * dpr));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (!count) return;
    // A shown box larger than the part is framed too, so the part shows inside it.
    const frame = Math.max(size, boxes.extent());
    const dist = (frame * 1.6) / cam.zoom;
    let mv = translate(-centre[0], -centre[1], -centre[2]);
    mv = mul(rotZ(-cam.azim), mv);
    mv = mul(rotX(cam.elev - Math.PI / 2), mv);
    mv = mul(translate(0, 0, -dist), mv);
    const mvp = mul(perspective(0.7, w / h, dist / 50, dist + frame * 4), mv);
    gl.useProgram(prog);
    gl.enable(gl.DEPTH_TEST);
    gl.uniformMatrix4fv(mvpLoc, false, mvp);
    gl.uniformMatrix4fv(mvLoc, false, mv);
    for (const [k, n] of Object.entries(SIZE)) {
      gl.bindBuffer(gl.ARRAY_BUFFER, buf[k]);
      gl.enableVertexAttribArray(loc[k]);
      gl.vertexAttribPointer(loc[k], n, gl.FLOAT, false, 0, 0);
    }
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.uniform1f(seeLoc, 0);
    gl.drawArrays(gl.TRIANGLES, 0, count);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.uniform1f(seeLoc, 1);
    gl.drawArrays(gl.TRIANGLES, 0, count);
    gl.depthMask(true);
    boxes.draw(mvp, canvas.clientWidth, canvas.clientHeight);
    // For the smoke test: what was drawn, and whether WebGL reported an error.
    canvas.dataset.triangles = String(count / 3);
    canvas.dataset.glError = String(gl.getError());
  }

  // colourOf(face id) -> {c: [r, g, b], a: alpha, f: shading floor}.
  function paint(colourOf) {
    const col = new Float32Array(count * 4);
    const floor = new Float32Array(count);
    for (let i = 0; i < count; i++) {
      const { c, a, f } = colourOf(faceOf[i]);
      col.set([c[0], c[1], c[2], a], i * 4);
      floor[i] = f;
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.c);
    gl.bufferData(gl.ARRAY_BUFFER, col, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.f);
    gl.bufferData(gl.ARRAY_BUFFER, floor, gl.STATIC_DRAW);
    // For the theme test: the colours and the floor of the marked faces now drawn.
    canvas.dataset.palette = JSON.stringify(colours);
    canvas.dataset.floor = String(FLOOR_MARKED);
    draw();
  }

  // faces: [{id, p: [x,y,z,...], t: [i,j,k,...]}]. The colours come with setKinds.
  function setPart(faces) {
    count = faces.reduce((s, f) => s + f.t.length, 0);
    const pos = new Float32Array(count * 3);
    const nor = new Float32Array(count * 3);
    faceOf = new Int32Array(count);
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    let v = 0;
    for (const f of faces) {
      for (let i = 0; i < f.t.length; i += 3) {
        const q = [0, 1, 2].map((k) => f.p.slice(f.t[i + k] * 3, f.t[i + k] * 3 + 3));
        const e1 = q[1].map((x, k) => x - q[0][k]);
        const e2 = q[2].map((x, k) => x - q[0][k]);
        const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
        for (const pt of q) {
          pos.set(pt, v * 3);
          nor.set(n, v * 3);
          faceOf[v] = f.id;
          for (let k = 0; k < 3; k++) {
            lo[k] = Math.min(lo[k], pt[k]);
            hi[k] = Math.max(hi[k], pt[k]);
          }
          v++;
        }
      }
    }
    bounds = [lo, hi];
    centre = lo.map((x, k) => (x + hi[k]) / 2);
    size = Math.max(1e-6, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]));
    resetCamera();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.p);
    gl.bufferData(gl.ARRAY_BUFFER, pos, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.n);
    gl.bufferData(gl.ARRAY_BUFFER, nor, gl.STATIC_DRAW);
    chosen = null;
    setKinds(new Map());
  }

  // kinds: face id -> kind of finding (the shown kinds only, list.js faceKinds). Each such face
  // takes the colour of its kind; a face of no shown kind has no colour.
  function setKinds(kinds) {
    base = new Map([...kinds].map(([id, kind]) => [id, kind in VARS ? kind : "note"]));
    // For the smoke test: the kinds that colour a face.
    canvas.dataset.kinds = [...new Set(kinds.values())].sort().join(" ");
    repaint();
  }

  // Marks the faces of the chosen finding in yellow (null: none). The other coloured faces keep
  // their colours. `rule`: the rule of the chosen finding; MACH-TRAVEL and MACH-STOCK mark their box.
  function highlight(ids, rule = null) {
    chosen = ids && ids.length ? new Set(ids) : null;
    boxes.choose(rule);
    repaint();
  }

  // The machine travel and the stock size in mm ({envelope, stock}: [x, y, z] or null).
  function setBoxes(sizes) {
    boxes.set(bounds[0], bounds[1], sizes);
  }

  // Faces without a colour are see-through while any face has one.
  function repaint() {
    const set = chosen ?? new Set();
    canvas.dataset.selected = String(set.size);
    canvas.dataset.coloured = String([...base.keys()].filter((id) => !set.has(id)).length);
    const other = { c: colours.base, a: set.size + base.size > 0 ? SEE_THROUGH : 1, f: FLOOR_BASE };
    const marked = (c) => ({ c, a: 1, f: FLOOR_MARKED });
    paint((id) => (set.has(id) ? marked(colours.selected) : base.has(id) ? marked(colours[base.get(id)]) : other));
  }

  // The theme changed: take its colours and draw again, with the same finding chosen.
  function refresh() {
    colours = palette(canvas);
    if (count) repaint();
  }

  let drag = null;
  canvas.addEventListener("pointerdown", (e) => {
    drag = { x: e.clientX, y: e.clientY };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!drag) return;
    cam.azim -= (e.clientX - drag.x) * 0.01;
    cam.elev = Math.max(-1.55, Math.min(1.55, cam.elev + (e.clientY - drag.y) * 0.01));
    drag = { x: e.clientX, y: e.clientY };
    draw();
  });
  canvas.addEventListener("pointerup", () => (drag = null));
  canvas.addEventListener("pointercancel", () => (drag = null));
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      cam.zoom = Math.max(0.2, Math.min(20, cam.zoom * Math.exp(-e.deltaY * 0.001)));
      draw();
    },
    { passive: false },
  );
  canvas.addEventListener("dblclick", () => {
    resetCamera();
    draw();
  });
  window.addEventListener("resize", draw);
  window.addEventListener("themechange", refresh);

  // A resize of the canvas by the page layout (narrow and wide screens) redraws it.
  if (typeof ResizeObserver === "function") new ResizeObserver(() => draw()).observe(canvas);

  return { setPart, setKinds, highlight, setBoxes, draw, refresh };
}
