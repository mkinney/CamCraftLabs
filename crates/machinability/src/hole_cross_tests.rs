//! Unit tests of MACH-HOLE-CROSS (CamCraftLabs#636): the four examples of the issue and its false
//! positives, on parts whose faces are meshed here from their equations. Faces share their mesh
//! points along an edge, as both readers write them. Part faces that a hole does not touch are
//! left out: the check reads the wall of the hole and its neighbours only.
use super::*;
use crate::brep::Edge;
use crate::rules::rules;
use std::f64::consts::{PI, TAU};

const N: usize = 96;

fn face(id: usize, kind: &str, normal: V) -> Face {
    Face {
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

fn tri(f: &mut Face, p: [V; 3]) {
    let x = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    f.area += len(x) / 2.0;
    let n = f.vertices.len();
    f.vertices.extend(p);
    f.triangles.push([n, n + 1, n + 2]);
}

/// Adds the band between two lines of points.
fn band(f: &mut Face, a: &[V], b: &[V]) {
    for i in 0..a.len().min(b.len()).saturating_sub(1) {
        for t in [[a[i], a[i + 1], b[i + 1]], [a[i], b[i + 1], b[i]]] {
            if len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) > 1e-9 {
                tri(f, t);
            }
        }
    }
}

/// A straight hole along Z or X: `at(angle, height)` gives a point of its wall.
#[derive(Clone, Copy)]
struct Bore {
    axis: V,
    through: V,
    r: f64,
}

impl Bore {
    fn z(x: f64, y: f64, r: f64) -> Bore {
        Bore {
            axis: [0.0, 0.0, 1.0],
            through: [x, y, 0.0],
            r,
        }
    }
    fn at(&self, a: f64, t: f64) -> V {
        let (c, s) = (self.r * a.cos(), self.r * a.sin());
        let p = self.through;
        if self.axis[2] > 0.5 {
            [p[0] + c, p[1] + s, p[2] + t]
        } else {
            [p[0] + t, p[1] + c, p[2] + s]
        }
    }
    fn wall(&self, id: usize) -> Face {
        Face {
            origin: Some(self.through),
            axis: Some(self.axis),
            radius: Some(self.r),
            concave: Some(true),
            ..face(id, "cylinder", [1.0, 0.0, 0.0])
        }
    }
    /// A ring of wall points at the heights `t(angle)`.
    fn line(&self, t: impl Fn(f64) -> f64) -> Vec<V> {
        (0..=N)
            .map(|i| {
                let a = TAU * i as f64 / N as f64;
                self.at(a, t(a))
            })
            .collect()
    }
}

fn edge(faces: [usize; 2], rim: &[V]) -> Edge {
    Edge {
        faces: faces.to_vec(),
        line: false,
        a: rim[0],
        b: rim[rim.len() - 1],
        mid: rim[rim.len() / 2],
    }
}

/// A flat ring round `rim`, `out` mm wide.
fn flat(id: usize, n: V, centre: V, rim: &[V], out: f64) -> Face {
    let mut f = face(id, "plane", n);
    f.origin = Some(rim[0]);
    let far: Vec<V> = rim
        .iter()
        .map(|p| add(*p, scale(unit(sub(*p, centre)), out)))
        .collect();
    band(&mut f, rim, &far);
    f
}

fn run(faces: Vec<Face>, edges: Vec<Edge>) -> Vec<Hit> {
    let brep = Brep {
        volume: 1.0,
        faces,
        edges,
    };
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    check(&r, &brep, &Mesh::from_brep(&brep))
}

fn measured(h: &Hit) -> &str {
    h.finding.why.measured.as_deref().unwrap_or("")
}

/// A hole along Z from z 0 up to a shaft along X of radius `big`, centred at height 0.
fn shaft_with_hole(big: f64, r: f64) -> Vec<Hit> {
    let g = Bore::z(0.0, 0.0, r);
    let top = g.line(|a| (big * big - (r * a.sin()).powi(2)).sqrt());
    let low = g.line(|_| 0.0);
    let mut wall = g.wall(0);
    band(&mut wall, &low, &top);
    let mut shaft = Face {
        origin: Some([0.0; 3]),
        axis: Some([1.0, 0.0, 0.0]),
        radius: Some(big),
        concave: Some(false),
        ..face(1, "cylinder", [0.0, 0.0, 1.0])
    };
    let far: Vec<V> = top.iter().map(|p| [p[0] * 3.0, p[1], p[2]]).collect();
    band(&mut shaft, &top, &far);
    let floor = flat(2, [0.0, 0.0, -1.0], [0.0; 3], &low, 2.0);
    run(
        vec![wall, shaft, floor],
        vec![edge([0, 1], &top), edge([0, 2], &low)],
    )
}

#[test]
fn a_radial_hole_in_a_shaft_ends_on_a_curved_face() {
    let h = shaft_with_hole(10.0, 2.5);
    assert_eq!(h.len(), 1, "{h:?}");
    let f = &h[0].finding;
    assert_eq!(f.rule_id, "MACH-HOLE-CROSS");
    assert_eq!(f.severity, findings::Severity::Costly);
    assert!(
        f.what
            .ends_with("D5.00 hole starts or ends on curved face 1"),
        "{}",
        f.what
    );
    assert_eq!(h[0].faces, vec![0, 1]);
}

#[test]
fn a_small_hole_in_a_very_large_round_is_as_good_as_square() {
    assert!(shaft_with_hole(500.0, 2.5).is_empty());
}

/// Two through holes of radius `r`, along Z and along X, whose axes are `e` mm apart in Y.
/// The wall of each is cut where it lies inside the other.
fn cross_holes(r: f64, e: f64) -> Vec<Hit> {
    let half = 15.0;
    let a = Bore::z(0.0, 0.0, r);
    let b = Bore {
        axis: [1.0, 0.0, 0.0],
        through: [0.0, e, 0.0],
        r,
    };
    let mut faces = vec![a.wall(0), b.wall(1)];
    // At angle t the wall point of `a` has y = r sin t; `b` covers heights under w there.
    let cut_a = |t: f64| (r * r - (r * t.sin() - e).powi(2)).max(0.0).sqrt();
    // The wall point of `b` has y = e + r cos t; `a` covers lengths under w there.
    let cut_b = |t: f64| (r * r - (e + r * t.cos()).powi(2)).max(0.0).sqrt();
    let mut edges = Vec::new();
    for s in [-1.0, 1.0] {
        let rim_a = a.line(|t| s * cut_a(t));
        let rim_b = b.line(|t| s * cut_b(t));
        band(&mut faces[0], &rim_a, &a.line(|_| s * half));
        band(&mut faces[1], &rim_b, &b.line(|_| s * half));
        // The readers give both faces the points of the shared edge: only where the cut is open.
        let shared: Vec<V> = rim_a.iter().copied().filter(|p| p[2] != 0.0).collect();
        for p in &shared {
            faces[0].vertices.push(*p);
            faces[1].vertices.push(*p);
        }
        edges.push(edge([0, 1], &shared));
    }
    run(faces, edges)
}

#[test]
fn two_equal_holes_at_right_angles_meet_with_the_point_in_solid_material() {
    let h = cross_holes(4.0, 0.0);
    assert_eq!(h.len(), 1, "one finding for the two holes: {h:?}");
    let f = &h[0].finding;
    assert!(
        f.what.ends_with("D8.00 hole and D8.00 hole meet"),
        "{}",
        f.what
    );
    assert_eq!(measured(&h[0]), POINT_IN_SOLID);
    assert_eq!(h[0].faces, vec![0, 1]);
}

#[test]
fn holes_that_only_graze_each_other_keep_the_point_in_solid_material() {
    let h = cross_holes(4.0, 5.0);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(measured(&h[0]), POINT_IN_SOLID);
}

#[test]
fn holes_that_cross_off_centre_are_the_bad_case() {
    // Each axis is inside the other hole, 2 mm to one side.
    let h = cross_holes(4.0, 2.0);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(measured(&h[0]), POINT_IN_OPEN);
    assert!(h[0].finding.why.text.contains("Bad case"));
}

/// A D6 hole, 20 deep, with its axis `inside` mm inside the wall (the plane x = 0, material at
/// x < 0) of a pocket `deep` mm deep from the top.
fn hole_at_pocket_wall(inside: f64, deep: f64) -> Vec<Hit> {
    hole_with_cut(inside, deep, Cut::Pocket)
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    /// A pocket on one side.
    Pocket,
    /// A pocket on each side, the hole in the web between them.
    Web,
    /// A slit along X, narrower than the hole, that opens the same two sides.
    Slit,
}

fn hole_with_cut(inside: f64, deep: f64, cut: Cut) -> Vec<Hit> {
    let (r, top) = (3.0, 20.0);
    let g = Bore::z(-inside, 0.0, r);
    let floor = top - deep;
    let mut wall = g.wall(0);
    band(&mut wall, &g.line(|_| 0.0), &g.line(|_| floor));
    // The arc that stays above the pocket floor: from angle `open` round to TAU - open.
    let open = (inside / r).acos();
    let arc = |t: f64, from: f64, to: f64| -> Vec<V> {
        (0..=N)
            .map(|i| g.at(from + (to - from) * i as f64 / N as f64, t))
            .collect()
    };
    let parts = if cut != Cut::Pocket {
        vec![(open, PI - open), (PI + open, TAU - open)]
    } else {
        vec![(open, TAU - open)]
    };
    for (from, to) in parts {
        band(&mut wall, &arc(floor, from, to), &arc(top, from, to));
    }
    let mut faces = vec![wall];
    let mut edges = Vec::new();
    let mut add_wall = |angle: f64, out: f64| {
        let id = faces.len();
        for (sign, id) in [(1.0, id), (-1.0, id + 1)] {
            let (p, q) = (g.at(sign * angle, floor), g.at(sign * angle, top));
            let (n, to) = if cut == Cut::Slit {
                ([0.0, -sign, 0.0], [out * 12.0, 0.0, 0.0])
            } else {
                ([out, 0.0, 0.0], [0.0, sign * 12.0, 0.0])
            };
            let mut f = face(id, "plane", n);
            f.origin = Some(p);
            let far = |v: V| add(v, to);
            band(&mut f, &[p, q], &[far(p), far(q)]);
            faces.push(f);
            edges.push(edge([0, id], &[p, q]));
        }
    };
    add_wall(open, 1.0);
    if cut != Cut::Pocket {
        add_wall(PI - open, -1.0);
    }
    run(faces, edges)
}

#[test]
fn a_hole_with_its_axis_on_a_pocket_wall_is_the_bad_case() {
    // A shallow pocket, and deep ones that leave a whole ring at the bottom only, down to a ring
    // 0.05 mm high.
    for deep in [5.0, 12.0, 18.0, 19.5, 19.6, 19.95] {
        let h = hole_at_pocket_wall(0.0, deep);
        assert_eq!(h.len(), 1, "pocket {deep}: {h:?}");
        let f = &h[0].finding;
        assert!(
            f.what
                .ends_with("D6.00 hole breaks through its side at faces 1, 2"),
            "{}",
            f.what
        );
        assert_eq!(measured(&h[0]), POINT_IN_OPEN, "pocket {deep}");
    }
}

#[test]
fn a_hole_that_only_nicks_a_pocket_wall_keeps_its_point_in_solid_material() {
    let h = hole_at_pocket_wall(2.0, 12.0);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(measured(&h[0]), POINT_IN_SOLID);
    assert!(!h[0].finding.why.text.contains("Bad case"));
}

#[test]
fn a_scallop_with_no_whole_ring_is_not_a_hole() {
    // The pocket goes all the way down: a half round in a wall, as a corner relief is.
    assert!(hole_at_pocket_wall(0.0, 20.0).is_empty());
}

#[test]
fn a_slit_or_keyway_across_the_hole_is_cut_after_it() {
    assert!(hole_with_cut(2.0, 12.0, Cut::Slit).is_empty());
}

#[test]
fn a_hole_in_the_web_between_two_pockets_is_open_on_both_sides() {
    let h = hole_with_cut(2.0, 12.0, Cut::Web);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].finding.what.contains("breaks through its side"));
    assert_eq!(measured(&h[0]), POINT_IN_SOLID);
}

/// D6 through hole, 20 deep, with a coaxial D10 counterbore 8 deep: no finding. With
/// `countersink`, a cone to D10 in place of the counterbore.
fn stepped(countersink: bool) -> Vec<Hit> {
    let (a, b) = (Bore::z(0.0, 0.0, 3.0), Bore::z(0.0, 0.0, 5.0));
    let (low, mid) = (a.line(|_| 0.0), a.line(|_| 12.0));
    let (step, top) = (b.line(|_| 12.0), b.line(|_| 20.0));
    let mut small = a.wall(0);
    band(&mut small, &low, &mid);
    let up = [0.0, 0.0, 1.0];
    let (mut second, rim2) = if countersink {
        (face(1, "cone", up), top.clone())
    } else {
        (face(1, "plane", up), step.clone())
    };
    band(&mut second, &mid, &rim2);
    let mut faces = vec![small, second];
    let mut edges = vec![edge([0, 1], &mid)];
    if !countersink {
        let mut big = b.wall(2);
        band(&mut big, &step, &top);
        faces.push(big);
        edges.push(edge([1, 2], &step));
    }
    let id = faces.len();
    faces.push(flat(id, up, [0.0, 0.0, 20.0], &top, 3.0));
    edges.push(edge([id - 1, id], &top));
    run(faces, edges)
}

#[test]
fn a_counterbore_and_a_countersink_are_not_cross_holes() {
    assert!(stepped(false).is_empty());
    assert!(stepped(true).is_empty());
}

/// A hole from z 0 to the crown of a ball of radius `big` round the origin. Its rim is level.
fn ball_with_hole(big: f64, r: f64) -> Vec<Hit> {
    let ring = |r: f64| Bore::z(0.0, 0.0, r).line(|_| (big * big - r * r).sqrt());
    let g = Bore::z(0.0, 0.0, r);
    let (low, top) = (g.line(|_| 0.0), ring(r));
    let mut wall = g.wall(0);
    band(&mut wall, &low, &top);
    let mut ball = face(1, "sphere", [0.0, 0.0, 1.0]);
    band(&mut ball, &top, &ring(1.5 * r));
    band(&mut ball, &ring(1.5 * r), &ring(2.0 * r));
    run(vec![wall, ball], vec![edge([0, 1], &top)])
}

#[test]
fn a_hole_in_the_crown_of_a_ball_starts_on_a_curved_face() {
    assert_eq!(ball_with_hole(10.0, 2.5).len(), 1);
    assert!(ball_with_hole(500.0, 2.5).is_empty());
}
