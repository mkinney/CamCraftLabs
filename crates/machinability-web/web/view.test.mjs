// Unit tests of the 3D view's maths (CamCraftLabs#272): the feature edges, the faces each bounds
// and their loose ends (edges.js), and the camera (camera.js). No browser. Run: node --test crates/machinability-web/web/view.test.mjs

import assert from "node:assert/strict";
import test from "node:test";
import { VIEWS, bounds, eyeDir, facing, focusOn, modelView, outward, MIN_FOCUS } from "./camera.js";
import { edgeMarks, featureEdges, looseEnds } from "./edges.js";

// A face of two triangles over the corners a, b, c, d (counter-clockwise seen from outside).
const quad = (id, a, b, c, d) => ({ id, p: [...a, ...b, ...c, ...d], t: [0, 1, 2, 0, 2, 3] });
// The unit cube, faces 0..5: top, bottom, front (-Y), back (+Y), left (-X), right (+X).
const CUBE = [
  quad(0, [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]),
  quad(1, [0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]),
  quad(2, [0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]),
  quad(3, [0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]),
  quad(4, [0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]),
  quad(5, [1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]),
];

// Segments as sorted strings of their two end points, to compare without order.
function segments(edges) {
  const out = [];
  for (let i = 0; i < edges.length; i += 6) {
    const a = [...edges.slice(i, i + 3)].join(",");
    const b = [...edges.slice(i + 3, i + 6)].join(",");
    out.push(a < b ? `${a} ${b}` : `${b} ${a}`);
  }
  return out.sort();
}
const close = (a, b, what, eps = 1e-9) =>
  a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) < eps, `${what}: ${a} vs ${b}`));

test("the edges of a cube are its 12 B-rep edges, without the triangle diagonals", () => {
  const s = segments(featureEdges(CUBE));
  assert.equal(s.length, 12);
  assert.equal(new Set(s).size, 12, "each edge between two faces is drawn once");
  // No diagonal: every segment runs along one axis.
  for (const seg of s) {
    const [a, b] = seg.split(" ").map((p) => p.split(",").map(Number));
    assert.equal(a.filter((x, k) => x !== b[k]).length, 1, `axis-parallel: ${seg}`);
  }
});

test("a closed band has no line on its seam, only its two rims", () => {
  // A square tube cut open at x=0,y=0: column 4 has the same points as column 0.
  const ring = [[0, 0], [1, 0], [1, 1], [0, 1], [0, 0]];
  const p = [...ring.flatMap(([x, y]) => [x, y, 0]), ...ring.flatMap(([x, y]) => [x, y, 1])];
  const t = [];
  for (let c = 0; c < 4; c++) t.push(c, c + 1, 6 + c, c, 6 + c, 5 + c);
  const s = segments(featureEdges([{ id: 0, p, t }]));
  assert.equal(s.length, 8, s.join("; "));
  for (const seg of s) {
    const zs = seg.split(" ").map((q) => Number(q.split(",")[2]));
    assert.equal(zs[0], zs[1], `a rim, not the seam or a side: ${seg}`);
  }
});

test("no faces, no edges; a face alone gives its boundary", () => {
  assert.equal(featureEdges([]).length, 0);
  assert.equal(segments(featureEdges([CUBE[0]])).length, 4);
});

test("each edge knows the two faces it bounds, and the edges of the coloured faces are marked", () => {
  const owners = [];
  const edges = featureEdges(CUBE, owners);
  assert.equal(owners.length, edges.length / 6);
  // The cube's faces in pairs: opposite faces (0-1, 2-3, 4-5) share no edge, the others one each.
  const pairs = owners.map((ids) => [...ids].sort().join("-")).sort();
  assert.deepEqual(pairs, ["0-2", "0-3", "0-4", "0-5", "1-2", "1-3", "1-4", "1-5", "2-4", "2-5", "3-4", "3-5"]);
  // Two values per segment: the top face marks its 4 edges, at both ends; nothing marks none.
  const top = edgeMarks(owners, new Set([0]));
  assert.equal(top.length, edges.length / 3);
  assert.equal(top.reduce((s, x) => s + x, 0), 8);
  owners.forEach((ids, i) => assert.equal(top[i * 2], top[i * 2 + 1], `both ends of segment ${i}`));
  assert.equal(edgeMarks(owners, new Set()).reduce((s, x) => s + x, 0), 0);
  // Top and front: 4 + 4 edges, one shared, so 7.
  assert.equal(edgeMarks(owners, new Set([0, 2])).reduce((s, x) => s + x, 0), 14);
  // Without the list, the edges are the same.
  assert.deepEqual(featureEdges(CUBE), edges);
});

test("the edges of a closed part have no loose end; a face boundary drawn in pieces does", () => {
  assert.deepEqual(looseEnds(featureEdges(CUBE)), []);
  // One segment alone: both its ends are loose.
  assert.equal(looseEnds(new Float32Array([0, 0, 0, 1, 0, 0])).length, 2);
  // The cube without its top face: the open rim is still closed loops.
  assert.deepEqual(looseEnds(featureEdges(CUBE.slice(1))), []);
});

test("the box of the faces reads only the points their triangles use", () => {
  const stray = { ...CUBE[0], p: [...CUBE[0].p, 100, 100, 100] };
  const box = bounds([stray]);
  close(box.centre, [0.5, 0.5, 1], "centre without the stray point");
  assert.ok(Math.abs(box.size - Math.SQRT2) < 1e-12);
  assert.equal(bounds([{ id: 9, p: [5, 5, 5], t: [] }]), null, "no triangle, no box");
});

test("the standard views look from the named side, Z up", () => {
  const want = {
    Iso: [1, -1, 1].map((x) => x / Math.sqrt(3)),
    "Iso back": [-1, 1, 1].map((x) => x / Math.sqrt(3)),
    Top: [0, 0, 1],
    Bottom: [0, 0, -1],
    Front: [0, -1, 0],
    Back: [0, 1, 0],
    Right: [1, 0, 0],
    Left: [-1, 0, 0],
  };
  const seen = [];
  for (const sides of Object.values(VIEWS))
    for (const v of sides) {
      close(eyeDir(v.azim, v.elev), want[v.label], v.label, 1e-12);
      seen.push(v.label);
    }
  assert.deepEqual(seen.sort(), Object.keys(want).sort());
});

test("the model-view matrix puts the eye on +Z of the view, the target in front of it, and Z up", () => {
  const apply = (m, p) => [0, 1, 2].map((r) => m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r]);
  for (const [azim, elev] of [[0, 0], [0.7, 0.3], [-2, -0.9], [Math.PI / 2, 0]]) {
    const cam = { azim, elev, target: [3, -2, 5] };
    const mv = modelView(cam, 10);
    close(apply(mv, cam.target), [0, 0, -10], "target", 1e-5);
    const d = eyeDir(azim, elev);
    close(apply(mv, cam.target.map((x, k) => x + 10 * d[k])), [0, 0, 0], "eye", 1e-4);
  }
  // Front: world Z is up on the screen, world X to the right.
  const mv = modelView({ azim: 0, elev: 0, target: [0, 0, 0] }, 10);
  close([mv[8], mv[9], mv[10]], [0, 1, 0], "Z up", 1e-6);
  close([mv[0], mv[1], mv[2]], [1, 0, 0], "X right", 1e-6);
});

test("facing turns a direction back into the camera angles", () => {
  for (const [azim, elev] of [[0.3, 0.2], [-2.5, -1], [3, 1.2]]) {
    const f = facing(eyeDir(azim, elev));
    close(eyeDir(f.azim, f.elev), eyeDir(azim, elev), "round trip", 1e-12);
  }
  // Straight down keeps the azim it is given.
  assert.deepEqual(facing([0, 0, -2], 0.4), { azim: 0.4, elev: -Math.PI / 2 });
  assert.equal(facing([0, 0, 0]), null);
});

test("the zoom to a finding looks at its faces from outside and fits them", () => {
  const part = bounds(CUBE);
  close(part.centre, [0.5, 0.5, 0.5], "part centre");
  assert.ok(Math.abs(part.size - Math.sqrt(3)) < 1e-12);
  const cam = { azim: -0.6, elev: 0.5, zoom: 3, target: [0, 0, 0], radius: 9 };

  // The top face: seen from above, its centre as target.
  const top = focusOn(CUBE, new Set([0]), cam, part);
  close(eyeDir(top.azim, top.elev), [0, 0, 1], "top from above", 1e-12);
  close(top.target, [0.5, 0.5, 1], "top centre");
  assert.equal(top.zoom, 1);
  assert.ok(Math.abs(top.radius - Math.SQRT2) < 1e-12, "its box fills the view");

  // The right face: seen from +X.
  const right = focusOn(CUBE, new Set([5]), cam, part);
  close(eyeDir(right.azim, right.elev), [1, 0, 0], "right from +X", 1e-12);

  // Two faces across: the right and back faces, seen from between them.
  const corner = focusOn(CUBE, new Set([3, 5]), cam, part);
  close(eyeDir(corner.azim, corner.elev), [Math.SQRT1_2, Math.SQRT1_2, 0], "between", 1e-12);

  // Top and bottom cancel out: the camera keeps its direction but moves to them.
  assert.equal(outward(CUBE, new Set([0, 1])), null);
  const both = focusOn(CUBE, new Set([0, 1]), cam, part);
  assert.deepEqual([both.azim, both.elev], [cam.azim, cam.elev]);
  close(both.target, [0.5, 0.5, 0.5], "centre of both");

  // A tiny face keeps some of the part round it.
  const tiny = [...CUBE, quad(6, [0.5, 0.5, 1], [0.501, 0.5, 1], [0.501, 0.501, 1], [0.5, 0.501, 1])];
  const small = focusOn(tiny, new Set([6]), cam, bounds(tiny));
  assert.ok(Math.abs(small.radius - Math.sqrt(3) * MIN_FOCUS) < 1e-12);

  // Faces that are not in the part: no zoom.
  assert.equal(focusOn(CUBE, new Set([42]), cam, part), null);
});
