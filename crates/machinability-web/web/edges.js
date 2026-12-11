// The feature edges of the 3D view (CamCraftLabs#272): the B-rep edges of the part, not the mesh
// triangles. Original code. The mesher puts the points of each edge's polyline on the boundary of
// the faces that meet there (src/mesh.rs), so the boundary of each face's triangles is the B-rep
// edges of that face. A side of a triangle that no other triangle of the same face shares is on the
// boundary. A seam of a closed face (a cylinder cut open in its parameters) has the same 3D points
// on both sides, so it is shared and is not drawn, as a CAD program draws no line there.
//
// A curved face meshed with an inner grid gets extra points on its straight boundary chords
// (mesh.rs `densify`), on the chord, so its neighbour, which has the chord whole, meets it without
// a gap. Its pieces of the chord and the neighbour's whole chord are then both on the boundary;
// they lie on one line, and each is told the faces of the other.

// A point by its coordinates, to 1 µm (the page gets them rounded to that).
const pointKey = (p, i) => `${p[i * 3].toFixed(3)},${p[i * 3 + 1].toFixed(3)},${p[i * 3 + 2].toFixed(3)}`;
// How far a piece may lie off the chord it is on (mm): the rounding of the points to 1 µm.
const ON_LINE = 0.002;

// faces: [{id, p: [x,y,z,...], t: [i,j,k,...]}]. Returns the edges as a Float32Array of segments
// (x0,y0,z0, x1,y1,z1, ...). An edge between two faces is given once. `owners`, when given, gets
// for each segment the ids of the faces it bounds, so the view can draw the edges of the coloured
// faces in another colour. On a closed part each segment has two.
export function featureEdges(faces, owners = null) {
  const segs = []; // {a: [x, y, z], b: [x, y, z], ids: [face ids]}
  const seen = new Map(); // segment key -> its index
  for (const f of faces) {
    // Sides of this face's triangles by their two end points: count and one copy of the points.
    const sides = new Map();
    for (let i = 0; i + 2 < f.t.length; i += 3) {
      for (let k = 0; k < 3; k++) {
        const a = f.t[i + k];
        const b = f.t[i + ((k + 1) % 3)];
        const ka = pointKey(f.p, a);
        const kb = pointKey(f.p, b);
        if (ka === kb) continue;
        const key = ka < kb ? `${ka}|${kb}` : `${kb}|${ka}`;
        const s = sides.get(key);
        if (s) s.n += 1;
        else sides.set(key, { n: 1, a, b });
      }
    }
    for (const [key, s] of sides) {
      if (s.n !== 1) continue;
      const at = seen.get(key);
      if (at !== undefined) {
        if (!segs[at].ids.includes(f.id)) segs[at].ids.push(f.id);
        continue;
      }
      seen.set(key, segs.length);
      segs.push({ a: f.p.slice(s.a * 3, s.a * 3 + 3), b: f.p.slice(s.b * 3, s.b * 3 + 3), ids: [f.id] });
    }
  }
  if (owners) {
    shareChords(segs);
    for (const s of segs) owners.push(s.ids);
  }
  return new Float32Array(segs.flatMap((s) => [...s.a, ...s.b]));
}

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
// Distance of point q from the segment a-b.
function offLine(q, a, b) {
  const d = sub(b, a);
  const l = dot(d, d);
  const t = l > 0 ? Math.max(0, Math.min(1, dot(sub(q, a), d) / l)) : 0;
  const e = sub(q, [a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2]]);
  return Math.sqrt(dot(e, e));
}

// The segments of one face that lie on a segment of another face (a chord in pieces): each takes
// the faces of the other. A grid of cells as large as the longest segment: a piece lies on a
// chord only if its middle does, so the chord is in the cell of the piece's middle.
function shareChords(segs) {
  const single = segs.filter((s) => s.ids.length === 1);
  const h = single.reduce((m, s) => Math.max(m, Math.sqrt(dot(sub(s.b, s.a), sub(s.b, s.a)))), 1e-9);
  const cell = (q) => q.map((x) => Math.floor(x / h));
  const grid = new Map();
  for (const s of single) {
    const [lo, hi] = [cell(s.a.map((x, k) => Math.min(x, s.b[k]) - ON_LINE)), cell(s.a.map((x, k) => Math.max(x, s.b[k]) + ON_LINE))];
    for (let x = lo[0]; x <= hi[0]; x++)
      for (let y = lo[1]; y <= hi[1]; y++)
        for (let z = lo[2]; z <= hi[2]; z++) {
          const k = `${x},${y},${z}`;
          if (!grid.has(k)) grid.set(k, []);
          grid.get(k).push(s);
        }
  }
  for (const s of single) {
    const mid = s.a.map((x, k) => (x + s.b[k]) / 2);
    for (const t of grid.get(cell(mid).join(",")) ?? []) {
      if (t === s || t.ids[0] === s.ids[0] || offLine(s.a, t.a, t.b) > ON_LINE || offLine(s.b, t.a, t.b) > ON_LINE) continue;
      for (const id of t.ids.slice(0, 1)) if (!s.ids.includes(id)) s.ids.push(id);
      if (!t.ids.includes(s.ids[0])) t.ids.push(s.ids[0]);
    }
  }
}

// One value per end point of the segments (two per segment): 1 when the segment bounds a face of
// `marked` (a Set of face ids), else 0. owners: as filled by featureEdges.
export function edgeMarks(owners, marked) {
  const out = new Float32Array(owners.length * 2);
  owners.forEach((ids, i) => {
    if (ids.some((id) => marked.has(id))) out.fill(1, i * 2, i * 2 + 2);
  });
  return out;
}

// The end points that only one segment reaches (to 1 µm), as "x,y,z" keys. The edges of a closed
// part form closed loops, so a loose end means a face boundary drawn in pieces (for the tests).
export function looseEnds(edges) {
  const count = new Map();
  for (let i = 0; i < edges.length / 3; i++) {
    const k = pointKey(edges, i);
    count.set(k, (count.get(k) ?? 0) + 1);
  }
  return [...count].filter(([, n]) => n < 2).map(([k]) => k);
}
