//! The outside corner of MOLD-CORNER (CamCraftLabs#614) on the issue's example: an open box
//! 60 x 40 x 20, wall and floor 2, its upright inside corners rounded R1, built here as a
//! B-rep with its mesh. Square outside corners are a finding (3.24 mm across, 1.62 x the wall);
//! outside corners R3 (inside radius + wall, as Round corners leaves them) are not.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{Mesh, V, cross, len, sub};
use mold::Settings;
use mold::corner_out::{Frame, behind_edge, right_section, rounded};
use std::collections::BTreeSet;

/// Segments of each quarter arc.
const N: usize = 8;

/// A rounded rectangle about the origin, counter-clockwise seen from +Z, 4 x (N + 1) points,
/// each corner arc from its start angle (a square corner repeats its point).
fn outline(hx: f64, hy: f64, r: f64) -> Vec<[f64; 2]> {
    let centres = [
        (hx - r, hy - r),
        (-(hx - r), hy - r),
        (-(hx - r), -(hy - r)),
        (hx - r, -(hy - r)),
    ];
    let mut out = Vec::new();
    for (k, (cx, cy)) in centres.iter().enumerate() {
        for i in 0..=N {
            let t = (k as f64 + i as f64 / N as f64) * std::f64::consts::FRAC_PI_2;
            out.push([cx + r * t.cos(), cy + r * t.sin()]);
        }
    }
    out
}

#[derive(Default)]
struct Builder {
    faces: Vec<Face>,
    edges: Vec<Edge>,
}

impl Builder {
    fn face(&mut self, kind: &str, normal: V, tris: Vec<[V; 3]>) -> usize {
        let id = self.faces.len();
        let mut f = Face {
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
        };
        for t in tris {
            let area = len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
            if area < 1e-12 {
                continue;
            }
            f.area += area;
            let at = f.vertices.len();
            f.vertices.extend(t);
            f.triangles.push([at, at + 1, at + 2]);
        }
        self.faces.push(f);
        id
    }

    fn edge(&mut self, faces: [usize; 2], a: V, b: V, mid: V, line: bool) {
        self.edges.push(Edge {
            faces: faces.to_vec(),
            line,
            a,
            b,
            mid,
        });
    }

    /// The side faces of `loop_` from z0 to z1 (outward, or into the pocket when `inner`): one
    /// plane for each straight side, one cylinder for each round corner. The face of each segment
    /// and each face's first and last segment, in order.
    fn sides(&mut self, l: &[[f64; 2]], r: f64, z: (f64, f64), inner: bool) -> Vec<usize> {
        let p = |i: usize, h: f64| [l[i % l.len()][0], l[i % l.len()][1], h];
        let quad = |i: usize| {
            let (a, b, c, d) = (p(i, z.0), p(i + 1, z.0), p(i + 1, z.1), p(i, z.1));
            if inner {
                vec![[a, d, c], [a, c, b]]
            } else {
                vec![[a, b, c], [a, c, d]]
            }
        };
        let mut of_segment = vec![usize::MAX; l.len()];
        for k in 0..4 {
            let start = k * (N + 1);
            if r > 0.0 {
                let tris = (start..start + N).flat_map(quad).collect();
                let id = self.face("cylinder", [0.0; 3], tris);
                let f = &mut self.faces[id];
                let t = k as f64 * std::f64::consts::FRAC_PI_2;
                f.origin = Some([l[start][0] - r * t.cos(), l[start][1] - r * t.sin(), z.0]);
                f.axis = Some([0.0, 0.0, 1.0]);
                f.radius = Some(r);
                f.concave = Some(inner);
                (start..start + N).for_each(|i| of_segment[i] = id);
            }
            let side = start + N;
            let id = self.face("plane", [0.0; 3], quad(side));
            of_segment[side] = id;
        }
        // Upright edges where the faces change.
        let m = l.len();
        for i in 0..m {
            let after = of_segment[i];
            // The face before point i, past the empty segments of a square corner.
            let before = (1..m)
                .map(|k| of_segment[(i + m - k) % m])
                .find(|f| *f != usize::MAX)
                .unwrap_or(usize::MAX);
            if before != after && before != usize::MAX && after != usize::MAX {
                let (a, b) = (p(i, z.0), p(i, z.1));
                let mid = [a[0], a[1], (z.0 + z.1) / 2.0];
                self.edge([before, after], a, b, mid, true);
            }
        }
        of_segment
    }

    /// Edges between the side faces of `l` and the flat face `flat` at height `h`.
    fn rim(&mut self, l: &[[f64; 2]], of_segment: &[usize], flat: usize, h: f64) {
        let p = |i: usize| [l[i % l.len()][0], l[i % l.len()][1], h];
        let mut i = 0;
        while i < l.len() {
            let f = of_segment[i];
            let mut j = i;
            while j + 1 < l.len() && of_segment[j + 1] == f {
                j += 1;
            }
            if f != usize::MAX {
                // An arc's middle point, or the middle of a straight side.
                let mid = if j > i {
                    p((i + j).div_ceil(2))
                } else {
                    [
                        (p(i)[0] + p(j + 1)[0]) / 2.0,
                        (p(i)[1] + p(j + 1)[1]) / 2.0,
                        h,
                    ]
                };
                self.edge([f, flat], p(i), p(j + 1), mid, j == i);
            }
            i = j + 1;
        }
    }
}

/// The open box with inside corners `ri` and outside corners `ro`.
fn open_box(ri: f64, ro: f64) -> Brep {
    let (o, n) = (outline(30.0, 20.0, ro), outline(28.0, 18.0, ri));
    let mut b = Builder::default();
    let up = |p: [f64; 2], h: f64| [p[0], p[1], h];
    fn ring(l: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()]))
    }
    let bottom = b.face(
        "plane",
        [0.0, 0.0, -1.0],
        ring(&o)
            .map(|(p, q)| [[0.0; 3], up(q, 0.0), up(p, 0.0)])
            .collect(),
    );
    let floor = b.face(
        "plane",
        [0.0, 0.0, 1.0],
        ring(&n)
            .map(|(p, q)| [[0.0, 0.0, 2.0], up(p, 2.0), up(q, 2.0)])
            .collect(),
    );
    let top_tris = (0..o.len())
        .flat_map(|i| {
            let j = (i + 1) % o.len();
            [
                [up(o[i], 20.0), up(o[j], 20.0), up(n[j], 20.0)],
                [up(o[i], 20.0), up(n[j], 20.0), up(n[i], 20.0)],
            ]
        })
        .collect();
    let top = b.face("plane", [0.0, 0.0, 1.0], top_tris);
    let outer = b.sides(&o, ro, (0.0, 20.0), false);
    let inner = b.sides(&n, ri, (2.0, 20.0), true);
    b.rim(&o, &outer, bottom, 0.0);
    b.rim(&o, &outer, top, 20.0);
    b.rim(&n, &inner, top, 20.0);
    b.rim(&n, &inner, floor, 2.0);
    Brep {
        volume: 60.0 * 40.0 * 20.0 - 56.0 * 36.0 * 18.0,
        faces: b.faces,
        edges: b.edges,
    }
}

fn frame() -> Frame {
    Frame {
        wall: 2.0,
        pull: [0.0, 0.0, 1.0],
        parting: 0.0,
    }
}

/// The MOLD-CORNER findings of the outside corners.
fn outside_findings(b: &Brep) -> Vec<findings::Finding> {
    let c = mold::check("box", b, &Settings::default()).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "MOLD-CORNER" && f.what.contains("outside corner"))
        .collect()
}

#[test]
fn the_section_of_a_right_corner_is_the_wall_when_the_outside_radius_is_inside_plus_wall() {
    assert!((right_section(2.0, 1.0, 0.0) - 3.243).abs() < 1e-3);
    assert!((right_section(2.0, 1.0, 3.0) - 2.0).abs() < 1e-12);
    assert!((right_section(2.0, 0.0, 0.0) - 2.0 * std::f64::consts::SQRT_2).abs() < 1e-12);
}

#[test]
fn square_outside_corners_behind_rounded_inside_corners_are_measured() {
    let b = open_box(1.0, 0.0);
    let corners = rounded(&b, &Mesh::from_brep(&b), &frame(), &BTreeSet::new());
    assert_eq!(corners.len(), 4);
    for c in &corners {
        assert!((c.radius - 1.0).abs() < 1e-9);
        assert_eq!(c.outside.radius, 0.0);
        assert!(c.outside.edge.is_some());
        assert!(
            (c.outside.section - right_section(2.0, 1.0, 0.0)).abs() < 0.01,
            "{c:?}"
        );
    }
}

#[test]
fn the_example_box_with_square_outside_corners_gives_the_finding() {
    let found = outside_findings(&open_box(1.0, 0.0));
    let [f] = found.as_slice() else {
        panic!("{found:#?}");
    };
    assert!(
        f.what
            .starts_with("Corner radius: 4 thick outside corner(s)"),
        "{}",
        f.what
    );
    let measured = f.why.measured.clone().unwrap_or_default();
    assert!(
        measured.contains("3.24 mm (1.62 x wall 2.00 mm)"),
        "{measured}"
    );
    assert!(f.why.limit.clone().unwrap_or_default().contains("R3.00"));
}

#[test]
fn outside_corners_of_inside_radius_plus_wall_give_no_finding() {
    let b = open_box(1.0, 3.0);
    let corners = rounded(&b, &Mesh::from_brep(&b), &frame(), &BTreeSet::new());
    assert_eq!(corners.len(), 4);
    for c in &corners {
        assert!((c.outside.radius - 3.0).abs() < 1e-9);
        assert!((c.outside.section - 2.0).abs() < 0.02, "{c:?}");
    }
    assert!(outside_findings(&b).is_empty());
}

#[test]
fn an_outside_edge_in_the_parting_plane_and_a_joint_are_left_out() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    // The upright outside edges at x = 30 lie in a parting plane across +X at 30.
    let across = Frame {
        pull: [1.0, 0.0, 0.0],
        parting: 30.0,
        ..frame()
    };
    assert_eq!(rounded(&b, &mesh, &across, &BTreeSet::new()).len(), 2);
    // A rounding next to a rib side or a boss is a joint: here the inside wall at x = 28.
    let wall = b
        .faces
        .iter()
        .find(|f| f.kind == "plane" && f.vertices.iter().all(|v| (v[0] - 28.0).abs() < 1e-9))
        .expect("the wall at x = 28")
        .id;
    assert_eq!(
        rounded(&b, &mesh, &frame(), &BTreeSet::from([wall])).len(),
        2
    );
}

#[test]
fn the_sharp_inside_floor_edges_have_their_outside_edge_in_the_parting_plane() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    let floor_edges: Vec<&Edge> = b
        .edges
        .iter()
        .filter(|e| e.a[2] == 2.0 && e.b[2] == 2.0)
        .collect();
    assert!(!floor_edges.is_empty());
    for e in floor_edges {
        assert_eq!(behind_edge(&b, &mesh, e, &frame()), None);
    }
}

#[test]
fn degenerate_input_gives_no_corner_and_no_panic() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    for wall in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        let f = Frame { wall, ..frame() };
        assert!(
            rounded(&b, &mesh, &f, &BTreeSet::new()).is_empty(),
            "{wall}"
        );
        assert!(
            b.edges
                .iter()
                .all(|e| behind_edge(&b, &mesh, e, &f).is_none())
        );
    }
    let zero_pull = Frame {
        pull: [0.0; 3],
        ..frame()
    };
    assert!(rounded(&b, &mesh, &zero_pull, &BTreeSet::new()).is_empty());
    // A negative radius on an inside rounding is no corner.
    let mut bad = b.clone();
    for f in bad.faces.iter_mut().filter(|f| f.concave == Some(true)) {
        f.radius = Some(-1.0);
    }
    assert!(rounded(&bad, &mesh, &frame(), &BTreeSet::new()).is_empty());
    let empty = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    assert!(rounded(&empty, &Mesh::from_brep(&empty), &frame(), &BTreeSet::new()).is_empty());
}

#[test]
fn the_outside_limit_is_marked_as_our_own_choice() {
    let r = mold::rules::rules().expect("rules");
    let m = &r.rules["MOLD-CORNER"];
    assert_eq!(m.limits.get("outside_section_ratio"), Some(&1.25));
    assert!(m.numbers.contains("our own choice"), "{}", m.numbers);
    assert!(m.source.contains("Bayer") && m.source.contains("TDM-1"));
}
