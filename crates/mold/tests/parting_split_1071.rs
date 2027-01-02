//! CamCraftLabs#1071: a lower-edge rounding that is cut into faces one above the other raises the
//! default parting plane as one face does, also when a hole has a vertical wall that starts lower
//! than the upper slices; a side that flares out over a rounding is no slice of it.
//! Provenance: our own geometry, square parts meshed here from a side profile; the first case is
//! from a review of the pull request.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, dot, len, scale, sub, unit};
use mold::{Check, Settings};
use std::f64::consts::FRAC_PI_2;

/// A line of points of a side profile: half width, height.
type Line = Vec<[f64; 2]>;

/// A face of four-cornered patches, each given counter-clockwise from outside.
fn face(b: &mut Brep, kind: &str, patches: &[[V; 4]]) -> usize {
    let id = b.faces.len();
    let (mut sum, mut area, mut vertices) = ([0.0; 3], 0.0, vec![]);
    for [p, q, r, s] in patches {
        for t in [[*p, *q, *r], [*p, *r, *s]] {
            let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            area += len(n) / 2.0;
            sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
            b.volume += dot(t[0], cross(t[1], t[2])) / 6.0;
            vertices.extend(t);
        }
    }
    let triangles = (0..vertices.len() / 3).map(|i| [3 * i, 3 * i + 1, 3 * i + 2]);
    b.faces.push(Face {
        id,
        kind: kind.into(),
        area,
        normal: unit(sum),
        origin: None,
        axis: None,
        radius: None,
        concave: (kind == "cylinder").then_some(false),
        tolerance: 1e-7,
        triangles: triangles.collect(),
        vertices,
    });
    id
}

/// Corner `k` of the square of half width `p[0]` at height `p[1]`, counter-clockwise from above.
fn corner(p: [f64; 2], k: usize) -> V {
    let (x, y) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][k % 4];
    [x * p[0], y * p[0], p[1]]
}

/// The patch from side `k` of square `a` to that of square `b`, or the same turned over.
fn patch(a: [f64; 2], b: [f64; 2], k: usize, over: bool) -> [V; 4] {
    let [p, q, r, s] = [
        corner(a, k),
        corner(a, k + 1),
        corner(b, k + 1),
        corner(b, k),
    ];
    if over { [q, p, s, r] } else { [p, q, r, s] }
}

fn join(b: &mut Brep, faces: [usize; 2], p: V, q: V) {
    b.edges.push(Edge {
        faces: faces.to_vec(),
        line: true,
        a: p,
        b: q,
        mid: scale([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5),
        normals: None,
    });
}

/// A square block, 20 mm high, whose outside is `bands` from the bottom up (each one face a side)
/// with a square hole through it, one plane a side for each step of `hole`. The faces of the bands
/// come first, four a band.
fn block(bands: &[(&str, Line)], hole: &[[f64; 2]]) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let steps = hole.windows(2).map(|w| ("plane", w.to_vec())).collect();
    let mut rings = vec![];
    for (bands, inside) in [(bands.to_vec(), false), (steps, true)] {
        let mut ring = vec![];
        for (kind, line) in bands {
            let ids = [0, 1, 2, 3].map(|k| {
                let side = line.windows(2).map(|w| patch(w[0], w[1], k, inside));
                face(&mut b, kind, &side.collect::<Vec<_>>())
            });
            ring.push((ids, line[0], line[line.len() - 1]));
        }
        rings.push(ring);
    }
    let ends = |r: &[([usize; 4], [f64; 2], [f64; 2])]| (r[0].1, r[r.len() - 1].2);
    let ((low, high), (hole_low, hole_high)) = (ends(&rings[0]), ends(&rings[1]));
    let flat = |i, o, over| [0, 1, 2, 3].map(|k| patch(i, o, k, over));
    let bottom = face(&mut b, "plane", &flat(hole_low, low, false));
    let top = face(&mut b, "plane", &flat(hole_high, high, true));
    for ring in &rings {
        for k in 0..4 {
            let mut under = bottom;
            for (ids, from, to) in ring {
                join(
                    &mut b,
                    [under, ids[k]],
                    corner(*from, k),
                    corner(*from, k + 1),
                );
                let next = ids[(k + 1) % 4];
                join(
                    &mut b,
                    [ids[k], next],
                    corner(*from, k + 1),
                    corner(*to, k + 1),
                );
                under = ids[k];
            }
            let end = ring[ring.len() - 1].2;
            join(&mut b, [under, top], corner(end, k), corner(end, k + 1));
        }
    }
    b
}

/// An R2 rounding of 8 steps under a half width of 20 mm, cut into faces after the steps `cuts`.
fn rounding(cuts: &[usize]) -> Vec<(&'static str, Line)> {
    let at = |i: usize| {
        let a = FRAC_PI_2 * i as f64 / 8.0;
        [18.0 + 2.0 * a.sin(), 2.0 * (1.0 - a.cos())]
    };
    let mut from = 0;
    let mut bands = vec![];
    for to in cuts.iter().copied().chain([8]) {
        bands.push(("cylinder", (from..=to).map(at).collect()));
        from = to;
    }
    bands
}

fn run(b: &Brep) -> Check {
    let s = Settings {
        material: "pp".to_string(),
        ..Settings::default()
    };
    mold::check("part", b, &s).expect("check")
}

/// The faces of all undercut and strip findings.
fn held(c: &Check) -> Vec<usize> {
    let rules = ["MOLD-UNDERCUT", "MOLD-STRIP"];
    let marks = c.marks.iter();
    let mut ids: Vec<usize> = marks
        .filter(|m| rules.contains(&m.rule_id.as_str()))
        .flat_map(|m| m.faces.clone())
        .collect();
    ids.sort_unstable();
    ids
}

const CUTS: [&[usize]; 7] = [&[], &[1], &[4], &[6], &[7], &[3, 6], &[1, 2, 3, 4, 5, 6, 7]];

/// The mesh is closed and faces out: its volume is that of the block less that of the hole.
#[test]
fn the_block_is_closed() {
    let b = block(
        &[("plane", vec![[20.0, 0.0], [20.0, 20.0]])],
        &[[4.0, 0.0], [4.0, 20.0]],
    );
    assert!(
        (b.volume - 20.0 * (1600.0 - 64.0)).abs() < 1e-6,
        "{}",
        b.volume
    );
}

/// The vertical wall of the hole starts at 0.25 mm (or 1 mm), under the upper slices.
#[test]
fn a_cut_rounding_rises_as_one_beside_a_hole_with_a_low_wall() {
    for chamfer in [0.25, 1.0] {
        let hole = [[5.0, 0.0], [4.0, chamfer], [4.0, 20.0]];
        for wall in [20.0, 19.0] {
            for cuts in CUTS {
                let mut bands = rounding(cuts);
                let slices = 4 * bands.len();
                bands.push(("plane", vec![[20.0, 2.0], [wall, 20.0]]));
                let c = run(&block(&bands, &hole));
                let name = format!("cut at {cuts:?}, wall to {wall}, hole {chamfer}");
                let r = c.parting_raised.as_ref();
                let r = r.unwrap_or_else(|| panic!("{name}: not raised"));
                assert!((r.to - 2.0).abs() < 1e-6, "{name}: {}", r.to);
                let all = (0..slices).all(|f| r.faces.contains(&f));
                assert!(all, "{name}: {:?}", r.faces);
                assert_eq!(held(&c), [0; 0], "{name}");
            }
        }
    }
}

/// A hole that opens upward from under the raised plane is a core of the half above
/// (CamCraftLabs#1670): the plane rises to the top of the rounding for each cut, not to half height.
#[test]
fn a_cut_rounding_rises_as_one_beside_a_hole_that_opens_upward() {
    let hole = [[5.0, 0.0], [4.0, 0.25], [4.0, 1.5], [8.0, 20.0]];
    for cuts in CUTS {
        let mut bands = rounding(cuts);
        bands.push(("plane", vec![[20.0, 2.0], [20.0, 20.0]]));
        let c = run(&block(&bands, &hole));
        let to = c.parting_raised.as_ref().map(|r| r.to);
        assert!(
            to.is_some_and(|z| (z - 2.0).abs() < 1e-6),
            "{cuts:?}: {to:?}"
        );
        assert_eq!(held(&c), [0; 0], "{cuts:?}");
    }
}

/// A side that flares out at 45 degrees over the rounding is no slice of it once a vertical wall
/// starts lower: the plane goes to the top of the rounding and the flare is reported.
#[test]
fn a_flare_over_a_cut_rounding_is_still_reported() {
    let hole = [[5.0, 0.0], [4.0, 0.25], [4.0, 20.0]];
    for cuts in CUTS {
        let mut bands = rounding(cuts);
        let flare = 4 * bands.len();
        bands.push(("plane", vec![[20.0, 2.0], [25.0, 7.0]]));
        bands.push(("plane", vec![[25.0, 7.0], [25.0, 20.0]]));
        let c = run(&block(&bands, &hole));
        let to = c.parting_raised.as_ref().map(|r| r.to);
        assert!(
            to.is_some_and(|z| (z - 2.0).abs() < 1e-6),
            "{cuts:?}: {to:?}"
        );
        let expect: Vec<usize> = (flare..flare + 4).collect();
        assert_eq!(held(&c), expect, "{cuts:?}");
    }
}
