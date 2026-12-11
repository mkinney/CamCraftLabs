// The 3D view of machinability web (CamCraftLabs#97, #272). Original code on plain WebGL 1, no
// library: shaded triangles lit from beside the eye, a colour for each face, the part's B-rep edges
// as thin lines (edges.js), and an orbit camera (camera.js: drag to turn, wheel to zoom,
// double-click to reset, standard views, zoom to the chosen finding). Z is up, as in the file.
// The Envelope and Stock boxes are drawn by boxes.js (CamCraftLabs#276).

import { createBoxes } from "./boxes.js";
import { VIEWS, focusOn, modelView, mul, perspective } from "./camera.js";
import { featureEdges } from "./edges.js";

// Faces in two passes: the opaque ones (alpha 1) with depth writes, then the see-through ones
// blended on top, so marked faces inside the part (an undercut) show through the faces in front.
// A face of alpha 0 (other faces "Hidden") is not drawn at all. The shading of each vertex runs
// from its floor `f` (a face turned away from the light) to 1 (a face square to it).
const VS = `
attribute vec3 p; attribute vec3 n; attribute vec4 c; attribute float f;
uniform mat4 mvp; uniform mat4 mv;
varying vec4 vc; varying float lit;
void main() {
  gl_Position = mvp * vec4(p, 1.0);
  vec3 vn = normalize((mv * vec4(n, 0.0)).xyz);
  lit = f + (1.0 - f) * abs(dot(vn, normalize(vec3(-0.35, 0.45, 1.0))));
  vc = c;
}`;
const FS = `
precision mediump float;
uniform float seeThrough;
varying vec4 vc; varying float lit;
void main() {
  if (vc.a < 0.01 || (vc.a < 0.99) != (seeThrough > 0.5)) discard;
  gl_FragColor = vec4(vc.rgb * lit, vc.a);
}`;
// The edges: one colour, no light.
const LINE_VS = `
attribute vec3 p; uniform mat4 mvp;
void main() { gl_Position = mvp * vec4(p, 1.0); }`;
const LINE_FS = `
precision mediump float;
uniform vec4 colour;
void main() { gl_FragColor = colour; }`;
const SEE_THROUGH = 0.25;

// The colours come from the CSS variables of the theme (style.css, CamCraftLabs#270), the same
// variables as the legend: unsafe reddish purple, will fail vermillion, costly orange, note sky
// blue; the chosen finding is yellow. The edges are light on the dark view, and dark on Solid
// grey faces (CamCraftLabs#272). These are the light-theme values, used when a variable is missing.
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
const KINDS = ["unsafe", "will_fail", "costly", "note"];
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

// What the view buttons set (CamCraftLabs#272). others: "solid", "see-through" or "hidden".
export const DEFAULT_OPTIONS = { edges: true, others: "see-through", colours: true };
// The first camera. target and radius null: the whole part and its shown boxes.
const HOME = { azim: -0.6, elev: 0.5, zoom: 1, target: null, radius: null };

function shader(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? "shader");
  return s;
}
function program(gl, vs, fs) {
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl, gl.VERTEX_SHADER, vs));
  gl.attachShader(prog, shader(gl, gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog) ?? "link");
  return prog;
}

const round = (x) => Math.round(x * 1000) / 1000;

// Returns null when the browser has no WebGL; the page then shows the findings without a view.
// boxUi: the label layer and toggle buttons of the Envelope and Stock boxes (boxes.js).
export function createView(canvas, boxUi = {}) {
  const gl = canvas.getContext("webgl", { antialias: true });
  if (!gl) return null;
  const prog = program(gl, VS, FS);
  const SIZE = { p: 3, n: 3, c: 4, f: 1 };
  const loc = {};
  const buf = { e: gl.createBuffer() };
  for (const k of Object.keys(SIZE)) {
    loc[k] = gl.getAttribLocation(prog, k);
    buf[k] = gl.createBuffer();
  }
  const mvpLoc = gl.getUniformLocation(prog, "mvp");
  const mvLoc = gl.getUniformLocation(prog, "mv");
  const seeLoc = gl.getUniformLocation(prog, "seeThrough");
  const lineProg = program(gl, LINE_VS, LINE_FS);
  const lineP = gl.getAttribLocation(lineProg, "p");
  const lineMvp = gl.getUniformLocation(lineProg, "mvp");
  const lineColour = gl.getUniformLocation(lineProg, "colour");

  let count = 0;
  let edgeCount = 0; // vertices of the edge segments
  let faces = []; // the faces as given to setPart, for the zoom to a finding
  let part = { centre: [0, 0, 0], size: 1 }; // the whole part: box centre and diagonal
  let lo = [0, 0, 0]; // the part's bounding box, for the Envelope and Stock boxes
  let hi = [0, 0, 0];
  let faceOf = new Int32Array(0); // the face id of each vertex
  let base = new Map(); // face id -> its kind of finding (shown kinds only)
  let chosen = null; // face ids of the chosen finding, or null
  let colours = palette(canvas);
  const opts = { ...DEFAULT_OPTIONS };
  const cam = { ...HOME };
  let moved = () => {}; // told when the user turns or zooms the view by hand
  // Before any part, draw() stops before it needs the boxes.
  const boxes = createBoxes(gl, canvas, boxUi, () => draw());

  // The size framed for the whole part: a shown box larger than the part is framed too.
  const frame = () => Math.max(part.size, boxes.extent());
  // Sets the camera; draws unless `quiet` (a repaint follows).
  function setCamera(c, quiet = false) {
    for (const [k, x] of Object.entries(c)) cam[k] = x;
    if (!quiet) draw();
  }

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
    const radius = cam.radius ?? frame();
    const target = cam.target ?? part.centre;
    // For the smoke test: where the camera is.
    canvas.dataset.camera = JSON.stringify({
      azim: round(cam.azim), elev: round(cam.elev), zoom: round(cam.zoom), radius: round(radius), target: target.map(round),
    });
    const dist = (radius * 1.6) / cam.zoom;
    const mv = modelView({ ...cam, target }, dist);
    const mvp = mul(perspective(0.7, w / h, dist / 50, dist + Math.max(radius, frame()) * 4), mv);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.useProgram(prog);
    for (const [k, n] of Object.entries(SIZE)) {
      gl.bindBuffer(gl.ARRAY_BUFFER, buf[k]);
      gl.enableVertexAttribArray(loc[k]);
      gl.vertexAttribPointer(loc[k], n, gl.FLOAT, false, 0, 0);
    }
    gl.uniformMatrix4fv(mvpLoc, false, mvp);
    gl.uniformMatrix4fv(mvLoc, false, mv);
    // The faces a little behind their edges, so an edge on an opaque face is not hidden by it (also
    // a face seen square on, where only the units term pushes it back).
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(2, 8);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.uniform1f(seeLoc, 0);
    gl.drawArrays(gl.TRIANGLES, 0, count);
    // See-through faces over the opaque faces.
    gl.enable(gl.BLEND);
    // The colour blends; the alpha adds up, so a pixel over an opaque face stays opaque.
    gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.uniform1f(seeLoc, 1);
    gl.drawArrays(gl.TRIANGLES, 0, count);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.disable(gl.POLYGON_OFFSET_FILL);
    // The edges last, hidden only by opaque faces: through a see-through face they show sharp, so
    // the features behind it can be told apart.
    const edges = opts.edges ? edgeCount : 0;
    if (edges) {
      // The line program reads one attribute; the face program's others are switched off for it.
      for (const k of ["n", "c", "f"]) gl.disableVertexAttribArray(loc[k]);
      gl.useProgram(lineProg);
      gl.uniformMatrix4fv(lineMvp, false, mvp);
      gl.uniform4fv(lineColour, [...(opts.others === "solid" ? colours.edgeSolid : colours.edge), 1]);
      gl.bindBuffer(gl.ARRAY_BUFFER, buf.e);
      gl.enableVertexAttribArray(lineP);
      gl.vertexAttribPointer(lineP, 3, gl.FLOAT, false, 0, 0);
      gl.drawArrays(gl.LINES, 0, edges);
      gl.disableVertexAttribArray(lineP);
    }
    boxes.draw(mvp, canvas.clientWidth, canvas.clientHeight);
    // For the smoke test: what was drawn, and whether WebGL reported an error.
    canvas.dataset.triangles = String(count / 3);
    canvas.dataset.edges = String(edges / 2);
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
  function setPart(list) {
    faces = list;
    count = faces.reduce((s, f) => s + f.t.length, 0);
    const pos = new Float32Array(count * 3);
    const nor = new Float32Array(count * 3);
    faceOf = new Int32Array(count);
    lo = [Infinity, Infinity, Infinity];
    hi = [-Infinity, -Infinity, -Infinity];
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
    if (!count) [lo, hi] = [[0, 0, 0], [0, 0, 0]];
    part = { centre: lo.map((x, k) => (x + hi[k]) / 2), size: Math.max(1e-6, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2])) };
    const edges = featureEdges(faces);
    edgeCount = edges.length / 3;
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.p);
    gl.bufferData(gl.ARRAY_BUFFER, pos, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.n);
    gl.bufferData(gl.ARRAY_BUFFER, nor, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, buf.e);
    gl.bufferData(gl.ARRAY_BUFFER, edges, gl.STATIC_DRAW);
    chosen = null;
    reset(true);
    setKinds(new Map());
  }

  // kinds: face id -> kind of finding (the shown kinds only, list.js faceKinds). Each such face
  // takes the colour of its kind, unless the finding colours are off.
  function setKinds(kinds) {
    base = new Map([...kinds].map(([id, kind]) => [id, KINDS.includes(kind) ? kind : "note"]));
    // For the smoke test: the kinds that colour a face.
    canvas.dataset.kinds = [...new Set(kinds.values())].sort().join(" ");
    repaint();
  }

  // Marks the faces of the chosen finding in yellow (null: none) and turns and zooms the view to
  // them. The other coloured faces keep their colours. Dropping the mark leaves the camera.
  // `rule`: the rule of the chosen finding; MACH-TRAVEL and MACH-STOCK mark their box.
  function highlight(ids, rule = null) {
    chosen = ids && ids.length ? new Set(ids) : null;
    boxes.choose(rule);
    const to = chosen && focusOn(faces, chosen, cam, part);
    if (to) {
      moved();
      setCamera(to, true);
    }
    repaint();
  }

  // The machine travel and the stock size in mm ({envelope, stock}: [x, y, z] or null).
  function setBoxes(sizes) {
    boxes.set(lo, hi, sizes);
  }

  // The chosen faces are yellow; the coloured faces take their kind (when the colours are on);
  // the other faces are grey: solid, see-through or not drawn.
  function repaint() {
    const set = chosen ?? new Set();
    const kinds = opts.colours ? base : new Map();
    canvas.dataset.selected = String(set.size);
    canvas.dataset.coloured = String([...kinds.keys()].filter((id) => !set.has(id)).length);
    const alpha = { solid: 1, "see-through": SEE_THROUGH, hidden: 0 }[opts.others] ?? SEE_THROUGH;
    const other = { c: colours.base, a: alpha, f: FLOOR_BASE };
    const marked = (c) => ({ c, a: 1, f: FLOOR_MARKED });
    paint((id) => (set.has(id) ? marked(colours.selected) : kinds.has(id) ? marked(colours[kinds.get(id)]) : other));
  }

  // The view buttons: {edges, others, colours}; what is not given stays.
  function setOptions(o) {
    for (const [k, x] of Object.entries(o)) opts[k] = x;
    canvas.dataset.others = opts.others;
    canvas.dataset.colours = String(opts.colours);
    repaint();
  }

  // The theme changed: take its colours and draw again, with the same finding chosen.
  function refresh() {
    colours = palette(canvas);
    if (count) repaint();
  }

  // A standard view of VIEWS (back: its back side), of the whole part.
  function standard(name, back = false) {
    const v = VIEWS[name]?.[back ? 1 : 0];
    if (v) setCamera({ ...HOME, azim: v.azim, elev: v.elev });
  }
  // The whole part in the view, from where the eye is now.
  const fitAll = () => setCamera({ zoom: 1, target: null, radius: null });
  // The camera of a new part (double-click): the first view, of the whole part.
  function reset(quiet = false) {
    moved();
    setCamera(HOME, quiet === true);
  }

  let drag = null;
  canvas.addEventListener("pointerdown", (e) => {
    drag = { x: e.clientX, y: e.clientY };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!drag) return;
    moved();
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
      moved();
      setCamera({ zoom: Math.max(0.2, Math.min(20, cam.zoom * Math.exp(-e.deltaY * 0.001))) });
    },
    { passive: false },
  );
  canvas.addEventListener("dblclick", reset);
  window.addEventListener("resize", draw);
  // theme.js tells of a new theme (the toggle, or the system setting under Auto).
  window.addEventListener("themechange", refresh);

  // A resize of the canvas by the page layout (narrow and wide screens) redraws it.
  if (typeof ResizeObserver === "function") new ResizeObserver(() => draw()).observe(canvas);

  // For the smoke test (smoke-view.mjs): draws and reads the pixels at once, from the buffer just
  // drawn (RGBA, rows from the bottom).
  canvas.readPixels = () => {
    draw();
    const data = new Uint8Array(canvas.width * canvas.height * 4);
    gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, data);
    return { width: canvas.width, height: canvas.height, data };
  };

  const onMove = (f) => (moved = f);
  return { setPart, setKinds, highlight, setBoxes, draw, refresh, setOptions, standard, fitAll, reset, onMove };
}
