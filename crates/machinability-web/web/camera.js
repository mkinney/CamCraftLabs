// The camera of the 3D view (CamCraftLabs#97, #272): matrices, the standard views and the turn and
// zoom to the faces of a finding. Original code on the textbook formulas (column-major 4x4
// matrices as WebGL takes them, a perspective projection), no DOM, so Node tests it.
//
// The camera orbits a target point. `azim` and `elev` (radians) say where the eye is: it is in
// direction eyeDir(azim, elev) from the target. azim 0, elev 0 looks from -Y to +Y with Z up (the
// Front view); azim grows towards +X; elev pi/2 looks down from +Z (Top). Z is up, as in the file.

import { mark } from "./i18n.js";

export function mul(a, b) {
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
export function translate(x, y, z) {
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
export function perspective(fovy, aspect, near, far) {
  const f = 1 / Math.tan(fovy / 2);
  const m = new Float32Array(16);
  m[0] = f / aspect;
  m[5] = f;
  m[10] = (far + near) / (near - far);
  m[11] = -1;
  m[14] = (2 * far * near) / (near - far);
  return m;
}

// The model-view matrix: the target to the centre, turned, then `dist` in front of the eye.
export function modelView(cam, dist) {
  let mv = translate(-cam.target[0], -cam.target[1], -cam.target[2]);
  mv = mul(rotZ(-cam.azim), mv);
  mv = mul(rotX(cam.elev - Math.PI / 2), mv);
  return mul(translate(0, 0, -dist), mv);
}

// The unit direction from the target to the eye.
export function eyeDir(azim, elev) {
  return [Math.sin(azim) * Math.cos(elev), -Math.cos(azim) * Math.cos(elev), Math.sin(elev)];
}

// The azim and elev that put the eye in direction `d`. Straight up or down keeps `azim`.
export function facing(d, azim = 0) {
  const l = Math.hypot(d[0], d[1], d[2]);
  if (!(l > 0)) return null;
  const elev = Math.asin(Math.max(-1, Math.min(1, d[2] / l)));
  const flat = Math.hypot(d[0], d[1]) / l;
  return { azim: flat < 1e-6 ? azim : Math.atan2(d[0], -d[1]), elev };
}

// The standard views: a first click gives the first, a second click (or Shift) its back side.
// Iso looks from +X, -Y, +Z (front, right, top); its back side from -X, +Y, +Z.
const ISO = Math.atan(1 / Math.SQRT2);
export const VIEWS = {
  iso: [
    { label: mark("Iso"), azim: Math.PI / 4, elev: ISO },
    { label: mark("Iso back"), azim: (-3 * Math.PI) / 4, elev: ISO },
  ],
  top: [
    { label: mark("Top"), azim: 0, elev: Math.PI / 2 },
    { label: mark("Bottom"), azim: 0, elev: -Math.PI / 2 },
  ],
  front: [
    { label: mark("Front"), azim: 0, elev: 0 },
    { label: mark("Back"), azim: Math.PI, elev: 0 },
  ],
  right: [
    { label: mark("Right"), azim: Math.PI / 2, elev: 0 },
    { label: mark("Left"), azim: -Math.PI / 2, elev: 0 },
  ],
};

// The box of the triangle corners of the given faces (all faces when `ids` is null): {centre,
// size}, size being the box diagonal; null when no triangle. Like outward() and the view, it reads
// only the points that a triangle uses.
export function bounds(faces, ids = null) {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  for (const f of faces) {
    if (ids && !ids.has(f.id)) continue;
    for (const v of f.t)
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k], f.p[v * 3 + k]);
        hi[k] = Math.max(hi[k], f.p[v * 3 + k]);
      }
  }
  if (!(lo[0] <= hi[0])) return null;
  return { centre: lo.map((x, k) => (x + hi[k]) / 2), size: Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) };
}

// The area-weighted outward normal of the given faces (the mesh triangles are outward, step.rs
// `finish`), as a unit vector; null when the normals cancel out (for example the whole wall of a
// hole), then the view keeps its direction.
export function outward(faces, ids) {
  const sum = [0, 0, 0];
  let total = 0;
  for (const f of faces) {
    if (!ids.has(f.id)) continue;
    for (let i = 0; i + 2 < f.t.length; i += 3) {
      const q = [0, 1, 2].map((k) => f.p.slice(f.t[i + k] * 3, f.t[i + k] * 3 + 3));
      const e1 = q[1].map((x, k) => x - q[0][k]);
      const e2 = q[2].map((x, k) => x - q[0][k]);
      const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
      for (let k = 0; k < 3; k++) sum[k] += n[k];
      total += Math.hypot(n[0], n[1], n[2]);
    }
  }
  const l = Math.hypot(sum[0], sum[1], sum[2]);
  return total > 0 && l > 0.3 * total ? sum.map((x) => x / l) : null;
}

// Smallest zoom box of a finding, as a part of the whole part's size: a tiny face is shown with
// some of the part round it.
export const MIN_FOCUS = 0.2;

// The camera for the faces `ids` of a finding: the target at the centre of their box, the eye on
// their outward side (or where it was when the normals cancel), close enough that the box fills
// the view. `cam`: the camera now; part: bounds(faces) of the whole part.
export function focusOn(faces, ids, cam, part) {
  const box = bounds(faces, ids);
  if (!box || !part) return null;
  const n = outward(faces, ids);
  const turn = n ? facing(n, cam.azim) : null;
  return {
    azim: turn ? turn.azim : cam.azim,
    elev: turn ? turn.elev : cam.elev,
    zoom: 1,
    target: box.centre,
    radius: Math.max(box.size, part.size * MIN_FOCUS),
  };
}
