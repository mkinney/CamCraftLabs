// The feature edges of the 3D view (CamCraftLabs#272): the B-rep edges of the part, not the mesh
// triangles. Original code. The mesher puts the points of each edge's polyline on the boundary of
// the faces that meet there (src/mesh.rs), so the boundary of each face's triangles is the B-rep
// edges of that face. A side of a triangle that no other triangle of the same face shares is on the
// boundary. A seam of a closed face (a cylinder cut open in its parameters) has the same 3D points
// on both sides, so it is shared and is not drawn, as a CAD program draws no line there.

// A point by its coordinates, to 1 µm (the page gets them rounded to that).
const pointKey = (p, i) => `${p[i * 3].toFixed(3)},${p[i * 3 + 1].toFixed(3)},${p[i * 3 + 2].toFixed(3)}`;

// faces: [{id, p: [x,y,z,...], t: [i,j,k,...]}]. Returns the edges as a Float32Array of segments
// (x0,y0,z0, x1,y1,z1, ...). An edge between two faces is given once.
export function featureEdges(faces) {
  const out = [];
  const seen = new Set();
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
      if (s.n !== 1 || seen.has(key)) continue;
      seen.add(key);
      out.push(...f.p.slice(s.a * 3, s.a * 3 + 3), ...f.p.slice(s.b * 3, s.b * 3 + 3));
    }
  }
  return new Float32Array(out);
}
