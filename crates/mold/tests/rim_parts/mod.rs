//! The rimmed boxes and cups of the MOLD-WALL-VAR rim tests (CamCraftLabs#1068), and the check
//! that each mesh is closed and correct: every edge of a triangle is met by exactly one edge of
//! another triangle running the other way (an edge that ends inside a longer one is split at that
//! vertex), the triangles of a plane face turn to the face's normal, and the volume the triangles
//! enclose is the part's own (review of CamCraftLabs#1080: the old quads overlapped and had holes).
//! Provenance: our own test geometry; the issue's example box is CamCraftLabs#1068's.
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};
use std::collections::BTreeMap;

type Key = [i64; 3];

fn key(v: V) -> Key {
    v.map(|x| (x * 1e6).round() as i64)
}

/// Panics unless `b` is closed, each triangle turns outward and the mesh encloses `volume`.
pub fn assert_closed(b: &Brep, volume: f64) {
    let tris: Vec<[V; 3]> = b
        .faces
        .iter()
        .flat_map(|f| {
            f.triangles
                .iter()
                .map(|t| [f.vertices[t[0]], f.vertices[t[1]], f.vertices[t[2]]])
        })
        .collect();
    for f in b.faces.iter().filter(|f| len(f.normal) > 0.5) {
        for t in &f.triangles {
            let [a, bb, c] = [0, 1, 2].map(|k| f.vertices[t[k]]);
            let n = cross(sub(bb, a), sub(c, a));
            assert!(
                dot(n, f.normal) > 0.0,
                "face {} turns from its normal",
                f.id
            );
        }
    }
    let mut points: BTreeMap<Key, V> = BTreeMap::new();
    for t in &tris {
        for v in t {
            points.insert(key(*v), *v);
        }
    }
    let mut edges: BTreeMap<(Key, Key), usize> = BTreeMap::new();
    for t in &tris {
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            let d = sub(v, u);
            let l2 = dot(d, d);
            // The vertices that lie inside the edge split it.
            let mut cut: Vec<(f64, Key)> = vec![(0.0, key(u)), (1.0, key(v))];
            for (kw, w) in &points {
                let s = dot(sub(*w, u), d) / l2;
                let off = sub(sub(*w, u), d.map(|x| x * s));
                if s > 1e-9 && s < 1.0 - 1e-9 && dot(off, off) < 1e-12 {
                    cut.push((s, *kw));
                }
            }
            cut.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in cut.windows(2) {
                *edges.entry((w[0].1, w[1].1)).or_default() += 1;
            }
        }
    }
    for (&(a, b), &n) in &edges {
        let back = edges.get(&(b, a)).copied().unwrap_or(0);
        assert!(
            n == 1 && back == 1,
            "edge {a:?} {b:?}: {n} along, {back} back"
        );
    }
    let enclosed: f64 = tris
        .iter()
        .map(|[a, b, c]| dot(*a, cross(*b, *c)) / 6.0)
        .sum();
    assert!(
        (enclosed - volume).abs() <= 1e-6 * volume,
        "volume {enclosed}, want {volume}"
    );
}

fn face(id: usize, kind: &str, normal: V) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 0.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    }
}

#[derive(Default)]
struct Builder {
    faces: Vec<Face>,
}

/// The number of sides of the polygon of a round face.
const K: usize = 96;

/// The area of the polygon of radius `r` with K sides.
fn disk(r: f64) -> f64 {
    K as f64 / 2.0 * r * r * (std::f64::consts::TAU / K as f64).sin()
}

impl Builder {
    /// A plane face of convex quads, each wound to the face's normal.
    fn face(&mut self, normal: V, quads: Vec<[V; 4]>) {
        let mut f = face(self.faces.len(), "plane", normal);
        for q in quads {
            let q = if dot(cross(sub(q[1], q[0]), sub(q[2], q[0])), normal) < 0.0 {
                [q[0], q[3], q[2], q[1]]
            } else {
                q
            };
            let at = f.vertices.len();
            f.vertices.extend(q);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
        }
        self.faces.push(f);
    }

    /// The flat ring between the polygons of radius `r0` (0 for a disk) and `r1` at height `z`,
    /// facing down when `down`.
    fn ring(&mut self, r0: f64, r1: f64, z: f64, down: bool) {
        let mut f = face(
            self.faces.len(),
            "plane",
            [0.0, 0.0, if down { -1.0 } else { 1.0 }],
        );
        let pt = |r: f64, i: usize| {
            let t = (i % K) as f64 * std::f64::consts::TAU / K as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        for i in 0..K {
            let at = f.vertices.len();
            f.vertices
                .extend([pt(r0, i), pt(r1, i), pt(r1, i + 1), pt(r0, i + 1)]);
            let (a, b, c, d) = (at, at + 1, at + 2, at + 3);
            let mut tri =
                |t: [usize; 3]| f.triangles.push(if down { [t[0], t[2], t[1]] } else { t });
            tri([a, b, c]);
            if r0 > 0.0 {
                tri([a, c, d]);
            }
        }
        f.area = disk(r1) - disk(r0);
        self.faces.push(f);
    }

    /// The side of the prism of radius `rad` from z0 to z1: facing in when `inner`.
    fn shell(&mut self, rad: f64, z0: f64, z1: f64, inner: bool) {
        let mut f = face(self.faces.len(), "cylinder", [0.0; 3]);
        f.origin = Some([0.0, 0.0, z0]);
        f.axis = Some([0.0, 0.0, 1.0]);
        f.radius = Some(rad);
        f.concave = Some(inner);
        let step = std::f64::consts::TAU / K as f64;
        for i in 0..K {
            let (t0, t1) = (i as f64 * step, ((i + 1) % K) as f64 * step);
            let p = |t: f64, z: f64| [rad * t.cos(), rad * t.sin(), z];
            let at = f.vertices.len();
            f.vertices
                .extend([p(t0, z0), p(t1, z0), p(t1, z1), p(t0, z1)]);
            if inner {
                f.triangles.push([at, at + 2, at + 1]);
                f.triangles.push([at, at + 3, at + 2]);
            } else {
                f.triangles.push([at, at + 1, at + 2]);
                f.triangles.push([at, at + 2, at + 3]);
            }
            f.area += rad * step * (z1 - z0);
        }
        self.faces.push(f);
    }
}

impl From<Builder> for Brep {
    fn from(b: Builder) -> Brep {
        Brep {
            volume: 1.0,
            faces: b.faces,
            edges: Vec::new(),
        }
    }
}

/// The quad of the rectangle from (x0, y0) to (x1, y1) at height z.
fn flat(x0: f64, y0: f64, x1: f64, y1: f64, z: f64) -> [V; 4] {
    [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]
}

/// The quad of the side at x = `x` (when `on_x`) or y = `x`, from -`r` to `r`, z0 to z1.
fn side(on_x: bool, x: f64, r: f64, z0: f64, z1: f64) -> [V; 4] {
    let p = |u: f64, z: f64| if on_x { [x, u, z] } else { [u, x, z] };
    [p(-r, z0), p(r, z0), p(r, z1), p(-r, z1)]
}

/// The four sides of a square of half-width `r` from z0 to z1, facing out, or in when `inner`.
fn sides(b: &mut Builder, r: f64, z0: f64, z1: f64, inner: bool) {
    let o = if inner { -1.0 } else { 1.0 };
    b.face([o, 0.0, 0.0], vec![side(true, r, r, z0, z1)]);
    b.face([-o, 0.0, 0.0], vec![side(true, -r, r, z0, z1)]);
    b.face([0.0, o, 0.0], vec![side(false, r, r, z0, z1)]);
    b.face([0.0, -o, 0.0], vec![side(false, -r, r, z0, z1)]);
}

/// The square band between half-widths `a` and `b` (a < b) at height z: four quads that do not
/// overlap at the corners.
fn band(a: f64, b: f64, z: f64) -> Vec<[V; 4]> {
    vec![
        flat(-b, a, b, b, z),
        flat(-b, -b, b, -a, z),
        flat(a, -a, b, a, z),
        flat(-b, -a, -a, a, z),
    ]
}

/// A square open box `s` x `s` x `h` high, walls `w`, floor `f`, with a rim around the outside of
/// the top edge: `rw` wide (outward) and `rh` high (down from the top). Checked closed.
pub fn rimmed_box(s: f64, h: f64, w: f64, f: f64, rw: f64, rh: f64) -> Brep {
    let (hs, ro, ri, zb) = (s / 2.0, s / 2.0 + rw, s / 2.0 - w, h - rh);
    let mut b = Builder::default();
    b.face([0.0, 0.0, -1.0], vec![flat(-hs, -hs, hs, hs, 0.0)]);
    b.face([0.0, 0.0, 1.0], vec![flat(-ri, -ri, ri, ri, f)]);
    sides(&mut b, ri, f, h, true);
    sides(&mut b, hs, 0.0, zb, false);
    b.face([0.0, 0.0, -1.0], band(hs, ro, zb));
    sides(&mut b, ro, zb, h, false);
    b.face([0.0, 0.0, 1.0], band(ri, ro, h));
    let part: Brep = b.into();
    let volume = s * s * zb + 4.0 * ro * ro * rh - 4.0 * ri * ri * (h - f);
    assert_closed(&part, volume);
    part
}

/// A cup: outside radius `r`, height `h`, walls and floor `w` and `f`, with a bead around the
/// outside near the top: `bw` wide and `bh` high. Checked closed.
pub fn rimmed_cup(r: f64, h: f64, w: f64, f: f64, bw: f64, bh: f64) -> Brep {
    let (ri, rb, zb) = (r - w, r + bw, h - bh);
    let mut b = Builder::default();
    b.ring(0.0, r, 0.0, true);
    b.ring(0.0, ri, f, false);
    b.shell(ri, f, h, true);
    b.shell(r, 0.0, zb, false);
    b.shell(rb, zb, h, false);
    b.ring(r, rb, zb, true);
    b.ring(ri, rb, h, false);
    let part: Brep = b.into();
    let volume = disk(r) * zb + disk(rb) * bh - disk(ri) * (h - f);
    assert_closed(&part, volume);
    part
}

/// A square open box `s` x `s` x `h` high, walls `w`, with a ledge round the inside `lw` wide and `lh`
/// high whose top is `down` under the rim. `f` is the floor; with None the box is a frame, open below,
/// and the ledge is a lip at its foot (`down` is then not used). Checked closed.
pub fn ledged_box([s, h, w]: [f64; 3], f: Option<f64>, [lw, lh, down]: [f64; 3]) -> Brep {
    let (hs, ri) = (s / 2.0, s / 2.0 - w);
    let rl = ri - lw;
    let top = if f.is_some() { h - down } else { lh };
    let mut b = Builder::default();
    sides(&mut b, hs, 0.0, h, false);
    b.face([0.0, 0.0, 1.0], band(ri, hs, h));
    sides(&mut b, ri, top, h, true);
    b.face([0.0, 0.0, 1.0], band(rl, ri, top));
    sides(&mut b, rl, top - lh, top, true);
    let mut volume = 4.0 * (hs * hs - ri * ri) * h + 4.0 * (ri * ri - rl * rl) * lh;
    if let Some(f) = f {
        b.face([0.0, 0.0, -1.0], band(rl, ri, top - lh));
        sides(&mut b, ri, f, top - lh, true);
        b.face([0.0, 0.0, 1.0], vec![flat(-ri, -ri, ri, ri, f)]);
        b.face([0.0, 0.0, -1.0], vec![flat(-hs, -hs, hs, hs, 0.0)]);
        volume += 4.0 * ri * ri * f;
    } else {
        b.face([0.0, 0.0, -1.0], band(rl, hs, 0.0));
    }
    let part: Brep = b.into();
    assert_closed(&part, volume);
    part
}

/// A cup: outside radius `r`, height `h`, walls and floor `w`, with a shoulder round the inside `lw`
/// wide and `lh` high whose top is `down` under the rim. Checked closed.
pub fn shouldered_cup([r, h, w]: [f64; 3], [lw, lh, down]: [f64; 3]) -> Brep {
    let (ri, top) = (r - w, h - down);
    let rl = ri - lw;
    let mut b = Builder::default();
    b.ring(0.0, r, 0.0, true);
    b.ring(0.0, ri, w, false);
    b.shell(ri, w, top - lh, true);
    b.ring(rl, ri, top - lh, true);
    b.shell(rl, top - lh, top, true);
    b.ring(rl, ri, top, false);
    b.shell(ri, top, h, true);
    b.ring(ri, r, h, false);
    b.shell(r, 0.0, h, false);
    let part: Brep = b.into();
    let volume = disk(r) * h - disk(ri) * (h - w) + (disk(ri) - disk(rl)) * lh;
    assert_closed(&part, volume);
    part
}
