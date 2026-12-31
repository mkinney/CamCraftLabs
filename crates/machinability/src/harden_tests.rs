//! Unit tests of MACH-HARDEN (CamCraftLabs#617) on the example of the issue: a block 80 x 50 x 30
//! with a pocket (x from `wall` to 40, y 10 to 40, floor at z 10) whose wall corners are R4.
use super::*;
use crate::access;
use crate::brep::{Edge, Face};
use crate::geom::{dot, sub, unit};
use crate::material;
use crate::rules::rules;
use std::collections::{BTreeSet, HashMap};

const R: f64 = 4.0;
const CORNER_STEPS: usize = 6;
const FILLET_STEPS: usize = 4;

/// The faces of a part made of triangles, each face made on its first triangle.
struct Build {
    faces: Vec<Face>,
    names: HashMap<String, usize>,
}

impl Build {
    fn face(&mut self, name: &str, kind: &str, normal: V) -> usize {
        if let Some(&id) = self.names.get(name) {
            return id;
        }
        let id = self.faces.len();
        self.faces.push(Face {
            tolerance: 0.0,
            id,
            kind: kind.to_string(),
            area: 0.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices: Vec::new(),
            triangles: Vec::new(),
        });
        self.names.insert(name.to_string(), id);
        id
    }

    /// One triangle, turned so that its normal has a positive part along `out`.
    fn tri(&mut self, f: usize, a: V, b: V, c: V, out: V) {
        let n = cross(sub(b, a), sub(c, a));
        let (b, c) = if dot(n, out) < 0.0 { (c, b) } else { (b, c) };
        let face = &mut self.faces[f];
        let k = face.vertices.len();
        face.vertices.extend([a, b, c]);
        face.triangles.push([k, k + 1, k + 2]);
        face.area += len(n) / 2.0;
    }

    /// The edges: each pair of faces that shares two or more vertices.
    fn brep(self) -> Brep {
        let key = |v: &V| v.map(|x| (x * 1e6).round() as i64);
        let mut at: HashMap<[i64; 3], (V, BTreeSet<usize>)> = HashMap::new();
        for f in &self.faces {
            for v in &f.vertices {
                at.entry(key(v))
                    .or_insert((*v, BTreeSet::new()))
                    .1
                    .insert(f.id);
            }
        }
        let mut shared: HashMap<(usize, usize), Vec<V>> = HashMap::new();
        for (v, fs) in at.values() {
            let fs: Vec<usize> = fs.iter().copied().collect();
            for i in 0..fs.len() {
                for j in i + 1..fs.len() {
                    shared.entry((fs[i], fs[j])).or_default().push(*v);
                }
            }
        }
        let mut edges = Vec::new();
        let mut pairs: Vec<_> = shared.into_iter().filter(|(_, p)| p.len() >= 2).collect();
        pairs.sort_by_key(|(k, _)| *k);
        for ((f1, f2), pts) in pairs {
            let (mut a, mut b, mut far) = (pts[0], pts[1], 0.0);
            for p in &pts {
                for q in &pts {
                    if len(sub(*p, *q)) > far {
                        (a, b, far) = (*p, *q, len(sub(*p, *q)));
                    }
                }
            }
            let d = unit(sub(b, a));
            let line = pts.iter().all(|p| len(cross(sub(*p, a), d)) < 1e-6);
            edges.push(Edge {
                faces: vec![f1, f2],
                line,
                a,
                b,
                mid: scale(add(a, b), 0.5),
                normals: None,
            });
        }
        Brep {
            volume: 0.0,
            faces: self.faces,
            edges,
        }
    }
}

/// The pocket outline at inset `d`: the points of the R4 corners in order around, with the
/// class of the segment that starts at each point (a side 0..4 or a corner 0..4).
fn ring(c: V, half: [f64; 2], d: f64) -> Vec<(V, bool, usize)> {
    let r = R - d;
    let (a, b) = (half[0] - d, half[1] - d);
    let mut out = Vec::new();
    for k in 0..4 {
        let (sx, sy) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][k];
        let (ox, oy) = (c[0] + sx * (a - r), c[1] + sy * (b - r));
        for j in 0..=CORNER_STEPS {
            let t = (k as f64 * 90.0 - 90.0 + 90.0 * j as f64 / CORNER_STEPS as f64).to_radians();
            let p = [ox + r * t.cos(), oy + r * t.sin(), c[2]];
            // the last point of a corner starts the side after it
            out.push((p, j < CORNER_STEPS, k));
        }
    }
    out
}

/// The example part. `wall`: the thickness of the wall at x 0; `fillet`: the floor fillet
/// radius (0: a sharp floor edge).
fn part(wall: f64, fillet: f64) -> Brep {
    let (x0, x1, y0, y1, zf, top) = (wall, 40.0, 10.0, 40.0, 10.0, 30.0);
    let c = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0];
    let half = [(x1 - x0) / 2.0, (y1 - y0) / 2.0];
    let mut bld = Build {
        faces: Vec::new(),
        names: HashMap::new(),
    };
    // the profile of the pocket wall from the top down: (z, inset)
    let mut prof = vec![(top, 0.0), (zf + fillet, 0.0)];
    for j in 1..=FILLET_STEPS {
        if fillet > 0.0 {
            let p = (90.0 * j as f64 / FILLET_STEPS as f64).to_radians();
            prof.push((zf + fillet - fillet * p.sin(), fillet - fillet * p.cos()));
        }
    }
    let rings: Vec<Vec<(V, bool, usize)>> = prof
        .iter()
        .map(|&(z, d)| ring([c[0], c[1], z], half, d))
        .collect();
    let inside = [c[0], c[1], top];
    let side_n = [
        [-1.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    for (j, w) in rings.windows(2).enumerate() {
        let wall_band = j == 0;
        let n = w[0].len();
        for i in 0..n {
            let (p, corner, k) = w[0][i];
            let (q, r) = (w[0][(i + 1) % n].0, w[1][(i + 1) % n].0);
            let s = w[1][i].0;
            let f = match (wall_band, corner) {
                (true, false) => bld.face(&format!("wall{k}"), "plane", side_n[k]),
                (true, true) => bld.face(&format!("corner{k}"), "cylinder", [0.0, 0.0, 1.0]),
                (false, false) => bld.face(&format!("fillet{k}"), "cylinder", [0.0, 0.0, 1.0]),
                (false, true) => bld.face(&format!("fcorner{k}"), "torus", [0.0, 0.0, 1.0]),
            };
            let mid = scale(add(add(p, q), add(r, s)), 0.25);
            let out = sub(inside, mid);
            bld.tri(f, p, q, r, out);
            bld.tri(f, p, r, s, out);
        }
    }
    let floor = bld.face("floor", "plane", [0.0, 0.0, 1.0]);
    let last = rings
        .last()
        .map(|r| r.iter().map(|x| x.0).collect::<Vec<V>>())
        .unwrap_or_default();
    let fc = [c[0], c[1], zf];
    for i in 0..last.len() {
        bld.tri(
            floor,
            fc,
            last[i],
            last[(i + 1) % last.len()],
            [0.0, 0.0, 1.0],
        );
    }
    // the top face: from the pocket rim out to the block's edge, along rays from the pocket centre
    let tf = bld.face("top", "plane", [0.0, 0.0, 1.0]);
    let rim: Vec<V> = rings[0].iter().map(|x| x.0).collect();
    let corners = [
        [80.0, 50.0, top],
        [0.0, 50.0, top],
        [0.0, 0.0, top],
        [80.0, 0.0, top],
    ];
    let outer = |p: V| -> (V, usize) {
        let u = sub(p, [c[0], c[1], top]);
        let mut best = (f64::MAX, 0);
        for (side, t) in [
            (
                0,
                if u[0] > 0.0 {
                    (80.0 - c[0]) / u[0]
                } else {
                    f64::MAX
                },
            ),
            (
                1,
                if u[1] > 0.0 {
                    (50.0 - c[1]) / u[1]
                } else {
                    f64::MAX
                },
            ),
            (2, if u[0] < 0.0 { -c[0] / u[0] } else { f64::MAX }),
            (3, if u[1] < 0.0 { -c[1] / u[1] } else { f64::MAX }),
        ] {
            if t < best.0 {
                best = (t, side);
            }
        }
        (add([c[0], c[1], top], scale(u, best.0)), best.1)
    };
    let up = [0.0, 0.0, 1.0];
    for i in 0..rim.len() {
        let (p, q) = (rim[i], rim[(i + 1) % rim.len()]);
        let ((op, mut side), (oq, sq)) = (outer(p), outer(q));
        let mut prev = op;
        while side != sq {
            let k = corners[side];
            bld.tri(tf, p, prev, k, up);
            prev = k;
            side = (side + 1) % 4;
        }
        bld.tri(tf, p, prev, oq, up);
        bld.tri(tf, p, oq, q, up);
    }
    // the bottom and the four sides of the block
    let mid = [40.0, 25.0, 15.0];
    let quads: [(&str, [V; 4]); 5] = [
        (
            "bottom",
            [
                [0.0, 0.0, 0.0],
                [80.0, 0.0, 0.0],
                [80.0, 50.0, 0.0],
                [0.0, 50.0, 0.0],
            ],
        ),
        (
            "x0",
            [
                [0.0, 0.0, 0.0],
                [0.0, 50.0, 0.0],
                [0.0, 50.0, top],
                [0.0, 0.0, top],
            ],
        ),
        (
            "x80",
            [
                [80.0, 0.0, 0.0],
                [80.0, 50.0, 0.0],
                [80.0, 50.0, top],
                [80.0, 0.0, top],
            ],
        ),
        (
            "y0",
            [
                [0.0, 0.0, 0.0],
                [80.0, 0.0, 0.0],
                [80.0, 0.0, top],
                [0.0, 0.0, top],
            ],
        ),
        (
            "y50",
            [
                [0.0, 50.0, 0.0],
                [80.0, 50.0, 0.0],
                [80.0, 50.0, top],
                [0.0, 50.0, top],
            ],
        ),
    ];
    for (name, q) in quads {
        let centre = scale(add(add(q[0], q[1]), add(q[2], q[3])), 0.25);
        let out = sub(centre, mid);
        let f = bld.face(name, "plane", unit(out));
        bld.tri(f, q[0], q[1], q[2], out);
        bld.tri(f, q[0], q[2], q[3], out);
    }
    bld.brep()
}

fn steel(hardened: bool) -> Settings {
    Settings {
        material: "tool-steel-o1".into(),
        hardened,
        ..Settings::default()
    }
}

fn harden_hits(brep: &Brep, s: &Settings) -> Vec<Hit> {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let (_, mat) = material::lookup(&s.material).unwrap_or_else(|e| panic!("{e}"));
    let mesh = Mesh::from_brep(brep);
    let acc = access::compute(brep, &mesh, s);
    check(&r, brep, &mesh, &acc, s, &mat)
}

#[test]
fn the_failing_example_has_a_sharp_floor_edge_and_a_thin_wall() {
    let hits = harden_hits(&part(3.0, 0.0), &steel(true));
    let what: Vec<&str> = hits.iter().map(|h| h.finding.what.as_str()).collect();
    assert_eq!(hits.len(), 2, "{what:?}");
    assert!(
        what[0].contains("4 sharp inside edges, floor edges included"),
        "{what:?}"
    );
    assert!(
        what[1].contains("a 3.0 mm section joins a 30.0 mm section"),
        "{what:?}"
    );
    assert!(hits.iter().all(|h| h.finding.rule_id == RULE));
    // each cause offers its own fix and the air-hardening steel
    let fixes = |h: &Hit| {
        h.finding
            .suggestions
            .iter()
            .map(|s| s.fix.clone())
            .collect::<Vec<_>>()
    };
    assert!(fixes(&hits[0])[0].contains("bull-nose"));
    assert!(fixes(&hits[1])[0].contains("taper it into the thick one"));
    assert!(
        hits.iter()
            .all(|h| fixes(h).iter().any(|f| f.contains("air-hardening")))
    );
}

/// The limit that the rule names (its `why` and docs/machinability.md): an edge with a curved
/// face is not counted. The floor meets the four R4 corner faces in four arcs; the finding
/// counts the four straight edges and marks the floor and the four walls, not the corner faces.
#[test]
fn the_curved_floor_edges_are_not_counted_and_the_rule_says_so() {
    let brep = part(3.0, 0.0);
    let hits = harden_hits(&brep, &steel(true));
    let edge_hit = &hits[0];
    assert!(edge_hit.finding.what.contains("4 sharp inside edges"));
    for &f in &edge_hit.faces {
        assert_eq!(brep.faces[f].kind, "plane", "face {f} is not a plane");
    }
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let why = &r.rules[RULE].why;
    assert!(why.contains("a clean result does not mean that curved edges were checked"));
    assert!(why.contains("an edge shorter than 0.5 mm"));
}

#[test]
fn the_passing_example_with_a_floor_fillet_and_ten_mm_walls_has_none() {
    let hits = harden_hits(&part(10.0, 1.0), &steel(true));
    let what: Vec<&str> = hits.iter().map(|h| h.finding.what.as_str()).collect();
    assert!(hits.is_empty(), "{what:?}");
}

#[test]
fn the_setting_off_gives_no_finding() {
    assert!(harden_hits(&part(3.0, 0.0), &steel(false)).is_empty());
}

#[test]
fn a_material_that_is_not_a_steel_gives_no_finding() {
    let s = Settings {
        material: "aluminum-6061".into(),
        hardened: true,
        ..Settings::default()
    };
    assert!(harden_hits(&part(3.0, 0.0), &s).is_empty());
}

#[test]
fn the_analysis_reports_the_finding_with_the_setting_on_only() {
    let brep = part(3.0, 0.0);
    let count = |s: &Settings| {
        let a = crate::analysis::analyze("example", &brep, s).unwrap_or_else(|e| panic!("{e}"));
        a.report
            .findings
            .iter()
            .filter(|f| f.rule_id == RULE)
            .count()
    };
    assert_eq!(count(&steel(true)), 2);
    assert_eq!(count(&steel(false)), 0);
}
