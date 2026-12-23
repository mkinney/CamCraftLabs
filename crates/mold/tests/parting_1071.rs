//! CamCraftLabs#1071: the default parting plane rises over a rounded lower edge also when the walls
//! are drafted and the part has a side hole, and when a straight through hole reaches the bottom; a
//! coarse face tolerance hides no hook at the plane; a hook one mesh row high on a curved face is
//! found.
//! Provenance: our own geometry: the stored part `rounded_box_hole` (its script is in
//! tools/mold-parts) with its walls tapered here, and parts meshed here; the cases are from the
//! issue.

mod common;

use common::data;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, len, scale, sub, unit};
use mold::{Check, Settings, check};
use std::f64::consts::{FRAC_PI_2, PI};

fn run(b: &Brep, parting: Option<f64>, side_actions: Vec<V>) -> Check {
    let s = Settings {
        parting,
        side_actions,
        material: "pp".to_string(),
        ..Settings::default()
    };
    check("part", b, &s).expect("check")
}

/// The faces of each finding of `rule`.
fn faces(c: &Check, rule: &str) -> Vec<Vec<usize>> {
    c.marks
        .iter()
        .filter(|m| m.rule_id == rule)
        .map(|m| m.faces.clone())
        .collect()
}

fn undercuts(c: &Check) -> usize {
    faces(c, "MOLD-UNDERCUT").len() + faces(c, "MOLD-STRIP").len()
}

/// The stored box with an R2 lower edge and a D8 hole along Y, its walls tapered inward by
/// `taper` mm for each mm above Z = 2.
fn tapered(taper: f64) -> Brep {
    let path = data("test-parts/rounded_box_hole.brep.json");
    let mut b = machinability::reader::load(&path).expect("part");
    let (lo, hi) = b.bbox();
    let half = [(hi[0] - lo[0]) / 2.0, (hi[1] - lo[1]) / 2.0];
    let mid = [(hi[0] + lo[0]) / 2.0, (hi[1] + lo[1]) / 2.0];
    let lean = |p: V| -> V {
        let less = taper * (p[2] - lo[2] - 2.0).max(0.0);
        let at = |k: usize| mid[k] + (p[k] - mid[k]) * (1.0 - less / half[k]);
        [at(0), at(1), p[2]]
    };
    for f in &mut b.faces {
        f.vertices = f.vertices.iter().map(|v| lean(*v)).collect();
        if f.kind == "plane" {
            let sum = f.triangles.iter().fold([0.0; 3], |s, t| {
                let [p, q, r] = t.map(|i| f.vertices[i]);
                let n = cross(sub(q, p), sub(r, p));
                [s[0] + n[0], s[1] + n[1], s[2] + n[2]]
            });
            f.normal = unit(sum);
        }
    }
    for e in &mut b.edges {
        (e.a, e.b, e.mid) = (lean(e.a), lean(e.b), lean(e.mid));
    }
    b
}

/// Item 1: no wall is vertical and the side hole is held, and the plane still goes to the top of
/// the rounding. The hole stays found, with a slide along it as a side action.
#[test]
fn a_side_hole_in_drafted_walls_does_not_stop_the_raise() {
    for taper in [0.0, 0.005, 0.03, 0.08] {
        let b = tapered(taper);
        let c = run(&b, None, vec![[0.0, 1.0, 0.0]]);
        let r = c.parting_raised.as_ref();
        let r = r.unwrap_or_else(|| panic!("taper {taper}: not raised"));
        assert!((r.to - 2.0).abs() < 1e-6, "taper {taper}: {}", r.to);
        assert_eq!(r.faces.len(), 4, "taper {taper}: {:?}", r.faces);
        assert_eq!(undercuts(&c), 0, "taper {taper}: the rounding is reported");
        let hole = faces(&c, "MOLD-SIDE-ACTION");
        assert_eq!(hole.len(), 1, "taper {taper}: {hole:?}");
        // Without the slide the hole is the one undercut.
        let c = run(&b, None, vec![]);
        assert!(c.parting_raised.is_some(), "taper {taper}");
        assert_eq!(faces(&c, "MOLD-UNDERCUT"), hole, "taper {taper}");
    }
}

fn add(b: &mut Brep, kind: &str, triangles: Vec<[V; 3]>) -> usize {
    let id = b.faces.len();
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    for [p, q, r] in &triangles {
        let n = cross(sub(*q, *p), sub(*r, *p));
        area += len(n) / 2.0;
        sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
        b.volume += machinability::geom::dot(*p, cross(*q, *r)) / 6.0;
    }
    b.faces.push(Face {
        id,
        kind: kind.into(),
        area,
        normal: if len(sum) > 1e-6 {
            unit(sum)
        } else {
            [1.0, 0.0, 0.0]
        },
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 1e-7,
        vertices: triangles.iter().flatten().copied().collect(),
        triangles: (0..triangles.len())
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect(),
    });
    id
}

/// A closed line round Z of `n` points at height `p[1]`: a square of half width `p[0]` for n = 4,
/// else a circle of that radius.
fn line(p: [f64; 2], n: usize) -> Vec<V> {
    let r = if n == 4 { p[0] * 2f64.sqrt() } else { p[0] };
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
            [r * a.cos(), r * a.sin(), p[1]]
        })
        .collect()
}

/// The band from `low` to `high`, facing away from the axis; one list of triangles a side.
fn band(low: &[V], high: &[V]) -> Vec<Vec<[V; 3]>> {
    let n = low.len();
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            vec![[low[i], low[j], high[j]], [low[i], high[j], high[i]]]
        })
        .collect()
}

/// A 40 x 40 x 20 mm block with its lower edges rounded by `r` and, unless `hole` is empty, a
/// square hole through it whose side runs through the points of `hole` (half width, height), from
/// the bottom to the top. The first four faces are the roundings.
fn block(r: f64, hole: &[[f64; 2]]) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let mut rounds = vec![Vec::new(); 4];
    let arc = |i: usize| {
        let a = FRAC_PI_2 * i as f64 / 8.0;
        line([20.0 - r + r * a.sin(), r * (1.0 - a.cos())], 4)
    };
    for i in 0..8 {
        for (side, t) in rounds.iter_mut().zip(band(&arc(i), &arc(i + 1))) {
            side.extend(t);
        }
    }
    let ids: Vec<usize> = rounds
        .into_iter()
        .map(|t| add(&mut b, "cylinder", t))
        .collect();
    for id in &ids {
        b.faces[*id].concave = Some(false);
    }
    let (low, high) = (line([20.0, r], 4), line([20.0, 20.0], 4));
    let walls = band(&low, &high)
        .into_iter()
        .map(|t| add(&mut b, "plane", t))
        .collect::<Vec<_>>();
    let ends = match hole {
        [first, .., last] => [*first, *last],
        _ => [[0.0, 0.0], [0.0, 20.0]],
    };
    for p in hole.windows(2) {
        for t in band(&line(p[1], 4), &line(p[0], 4)) {
            add(&mut b, "plane", t);
        }
    }
    let bottom = band(&line(ends[0], 4), &arc(0)).concat();
    let bottom = add(&mut b, "plane", bottom);
    let top = band(&high, &line(ends[1], 4)).concat();
    add(&mut b, "plane", top);
    for k in 0..4 {
        let foot = arc(0);
        for (pair, l) in [([bottom, ids[k]], &foot), ([ids[k], walls[k]], &low)] {
            let (p, q) = (l[k], l[(k + 1) % 4]);
            let mid = scale([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5);
            b.edges.push(Edge {
                faces: pair.to_vec(),
                line: true,
                a: p,
                b: q,
                mid,
            });
        }
    }
    assert!(b.volume > 0.0, "the part is inside out");
    b
}

/// Item 2: a straight through hole reaches the bottom, and the mold leaves it both ways.
#[test]
fn a_straight_through_hole_does_not_stop_the_raise() {
    for r in [1.0, 2.0, 3.0] {
        let c = run(&block(r, &[[4.0, 0.0], [4.0, 20.0]]), None, vec![]);
        let to = c.parting_raised.as_ref().map(|p| p.to);
        assert!(to.is_some_and(|z| (z - r).abs() < 1e-6), "R{r}: {to:?}");
        assert_eq!(undercuts(&c), 0, "R{r}");
    }
}

/// A through hole that is straight for 1 mm and then opens upward leaves the mold upward only: a
/// plane over the R2 rounding would hold its part from 1 to 2 mm, so the plane stays.
#[test]
fn a_through_hole_that_opens_upward_keeps_the_default() {
    let hole = [[4.0, 0.0], [4.0, 1.0], [8.0, 20.0]];
    let c = run(&block(2.0, &hole), None, vec![]);
    assert!(c.parting_raised.is_none(), "{:?}", c.parting_raised);
    assert_eq!(faces(&c, "MOLD-UNDERCUT").concat(), [0, 1, 2, 3]);
    // Under an R1 rounding only the straight part lies below the plane.
    let c = run(&block(1.0, &hole), None, vec![]);
    assert!(c.parting_raised.is_some());
    assert_eq!(undercuts(&c), 0);
}

/// Item 3: at the plane the user gave, the R0.4 lower edge hooks whatever the file's tolerance.
#[test]
fn a_coarse_face_tolerance_hides_no_hook_at_the_plane() {
    for tolerance in [1e-7, 1e-4, 0.01, 0.1, 1.0] {
        let mut b = block(0.4, &[]);
        for f in &mut b.faces {
            f.tolerance = tolerance;
        }
        let c = run(&b, Some(0.0), vec![]);
        let held = faces(&c, "MOLD-UNDERCUT").concat();
        assert_eq!(held, [0, 1, 2, 3], "tolerance {tolerance}");
    }
}

/// A round block 5 mm in radius whose side is one curved face of five rows `row` mm high that
/// lean `deg` inward, but the middle one outward when `hook`.
fn rows(deg: f64, row: f64, hook: bool) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let step = row * deg.to_radians().tan();
    let mut last = [5.0, 0.0];
    let mut side = vec![];
    for i in 0..5 {
        let out = if hook && i == 2 { step } else { -step };
        let next = [last[0] + out, last[1] + row];
        side.extend(band(&line(last, 48), &line(next, 48)).concat());
        last = next;
    }
    add(&mut b, "other", side);
    let bottom = band(&line([0.0, 0.0], 48), &line([5.0, 0.0], 48)).concat();
    add(&mut b, "plane", bottom);
    let top = band(&line(last, 48), &line([0.0, last[1]], 48)).concat();
    add(&mut b, "plane", top);
    b
}

/// Item 4: a hook one mesh row high, from 0.075 mm deep, is found when the samples are close
/// enough to land on the row; without the hook nothing is.
#[test]
fn a_hook_one_mesh_row_high_is_found() {
    for deg in [14.0, 17.0] {
        for row in [0.3, 0.4, 0.6] {
            for hook in [true, false] {
                let s = Settings {
                    parting: Some(0.0),
                    spacing: 0.2,
                    material: "pp".to_string(),
                    ..Settings::default()
                };
                let c = check("rows", &rows(deg, row, hook), &s).expect("check");
                let name = format!("{deg} degrees, rows of {row}, hook {hook}");
                assert_eq!(undercuts(&c), usize::from(hook), "{name}");
            }
        }
    }
}
