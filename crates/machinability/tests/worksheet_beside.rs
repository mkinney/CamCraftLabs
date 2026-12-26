//! Where to measure a round part with slots in its rim, and the size of a drafted or rounded rim
//! (CamCraftLabs#1395).
//! Provenance: our own tests, on parts built here.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/slotted.rs"]
mod slotted;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::{Brep, Face};
use machinability::geom::V;
use machinability::worksheet::{Answers, make, stock, words};
use machinability::{Settings, reader};
use shapes::{P, Shape, band, closed, disc, flats};
use slotted::{arc, slotted};
use turned::turn;

/// How the line that says where to measure ends.
const BESIDE: &str = " mm is measured over the round side, beside the slots or hollows";

fn text(b: &Brep) -> String {
    let s = make("part", b, &Settings::default(), &Answers::default()).expect("sheet");
    assert!(s.ready, "{}", words::text(&s, false));
    words::text(&s, false)
}

/// The slots lie where a caliper along the sides would go, so the page says where the size is.
#[test]
fn a_slotted_round_says_where_to_measure_it() {
    for (r, wide, deep) in [(30.0, 14.0, 10.0), (20.0, 8.0, 7.0)] {
        for deg in [0.0, 17.0, 45.0] {
            let page = text(&turn(&slotted([r, r], wide, deep, 0.0), deg));
            let want = format!("{}{BESIDE}", 2.0 * r);
            assert!(page.contains(&want), "{r} {deg}: {page}");
        }
    }
}

/// The page is for a person who holds the part and sees no axes: a round with a gap gets the line also
/// when the slots do not lie along the axes of the drawing.
#[test]
fn the_place_does_not_depend_on_the_angle() {
    let b = slotted([20.0, 20.0], 8.0, 7.0, 0.0);
    for deg in [0.0, 10.0, 30.0, 45.0] {
        assert_eq!(stock::beside(&turn(&b, deg)), Some(40.0), "{deg}");
    }
}

/// A plain disc has its diameter everywhere, and a flat has no round beside it to measure.
#[test]
fn a_round_without_a_gap_has_no_such_line() {
    for b in [disc(40.0, 12.0), flats(40.0, 12.0, 12.0, (1, 60.0))] {
        assert_eq!(stock::beside(&b), None);
    }
    assert!(!text(&disc(40.0, 12.0)).contains(BESIDE));
}

/// A rim that leans in, at its wider end the full round: the size is that of the wider end, as for an
/// upright rim, at every angle.
#[test]
fn a_drafted_rim_has_its_full_diameter() {
    for (r, wide, deep) in [(30.0, 14.0, 10.0), (20.0, 12.0, 8.0)] {
        for ends in [[r - 0.2, r], [r, r - 0.2]] {
            let b = slotted(ends, wide, deep, 0.0);
            for deg in [0.0, 17.0, 45.0, 90.0] {
                let b = turn(&b, deg);
                if ends[0] < ends[1] {
                    // Wider at its top, it has no hold and so no steps: only its size is asked.
                    let size = stock::full_size(&b);
                    assert!((size[0] - 2.0 * r).abs() < 1e-3, "{ends:?} {deg}: {size:?}");
                    assert!((size[1] - 2.0 * r).abs() < 1e-3, "{ends:?} {deg}: {size:?}");
                    assert_eq!(stock::beside(&b), Some(2.0 * r), "{ends:?} {deg}");
                    continue;
                }
                let page = text(&b);
                for want in [
                    format!("{0} x {0} mm over the sides", 2.0 * r),
                    format!("{}{BESIDE}", 2.0 * r),
                ] {
                    assert!(page.contains(&want), "{ends:?} {deg}: {page}");
                }
            }
        }
    }
}

/// The cones as the STEP reader writes them, in two halves of 24 sides each: the points turned by 17
/// degrees do not reach the sides of the part, the round does.
#[test]
fn a_cone_of_the_step_reader_is_a_round_side() {
    let file = data("../mold/test-parts/rubber_ring_flat.brep.json");
    let mut b = reader::load(&file).expect("load");
    // The outside of its ring: 26 mm wide where it is widest.
    let wide = |f: &Face| f.vertices.iter().any(|v| v[0].hypot(v[1]) > 12.9);
    b.faces.retain(|f| f.kind == "cone" && wide(f));
    assert_eq!(b.faces.len(), 2);
    let b = turn(&b, 17.0);
    let (lo, hi) = b.bbox();
    assert!(hi[0] - lo[0] < 25.999, "{lo:?} {hi:?}");
    let size = stock::full_size(&b);
    assert!((size[0] - 26.0).abs() < 1e-3, "{size:?}");
    assert!((size[1] - 26.0).abs() < 1e-3, "{size:?}");
    assert_eq!(stock::beside(&b), None);
}

/// The rim of a disc as faces of a torus (tube radius `t`, the middle of the tube at `major`), from
/// `low` to `high` degrees of the tube, one face for each arc.
fn bulge(major: f64, t: f64, (low, high): (f64, f64), arcs: &[[f64; 2]]) -> Brep {
    let mut s = Shape::default();
    let row = |i: usize| (low + (high - low) * i as f64 / 5.0).to_radians().sin_cos();
    for [from, to] in arcs {
        let line = |i: usize| -> Vec<P> { arc(major + t * row(i).1, *from, *to) };
        let bands = (0..5).flat_map(|i| {
            let (z0, z1) = (t + t * row(i).0, t + t * row(i + 1).0);
            band(&line(i), &line(i + 1), z0, z1)
        });
        s.round(t, bands.collect());
    }
    let mut b = s.done();
    for f in &mut b.faces {
        f.kind = "torus".into();
        (f.axis, f.origin) = (None, None);
    }
    b
}

/// A rounded rim is widest at the middle of its tube, between the points of the file.
#[test]
fn a_rounded_rim_has_its_full_diameter() {
    let four = [[14.0, 76.0], [104.0, 166.0], [194.0, 256.0], [284.0, 346.0]];
    for (tube, wide) in [((-90.0, 90.0), 60.0), ((-90.0, 0.0), 60.0)] {
        let b = bulge(24.0, 6.0, tube, &four);
        for deg in [0.0, 17.0] {
            let b = turn(&b, deg);
            let size = stock::full_size(&b);
            assert!((size[0] - wide).abs() < 1e-3, "{tube:?} {deg}: {size:?}");
            assert!((size[1] - wide).abs() < 1e-3, "{tube:?} {deg}: {size:?}");
        }
        assert_eq!(stock::beside(&b), Some(wide), "{tube:?}");
    }
}

/// A flat cut on a drafted round is no slot there either: the part is smaller over it.
#[test]
fn a_flat_on_a_drafted_round_is_no_slot() {
    let (r, low) = (20.0_f64, 19.8_f64);
    let x = 17.0;
    let edge = |r: f64| (x / r).acos().to_degrees();
    let line = |r: f64| arc(r, edge(r), 360.0 - edge(r));
    let mut s = Shape::default();
    s.round(r, band(&line(low), &line(r), 0.0, 12.0));
    let ends = |r: f64| [line(r)[12], line(r)[0]];
    s.plane([1.0, 0.0, 0.0], band(&ends(low), &ends(r), 0.0, 12.0));
    let mut b = s.done();
    let f = &mut b.faces[0];
    f.kind = "cone".into();
    (f.axis, f.origin, f.radius, f.concave) = (None, None, None, None);
    let size = stock::full_size(&b);
    assert!((size[0] - r - x).abs() < 1e-3, "{size:?}");
    assert!((size[1] - 2.0 * r).abs() < 1e-3, "{size:?}");
    assert_eq!(stock::beside(&b), None);
}

/// The part laid on its side, its axis along X or along Y.
fn laid(b: &Brep, along_x: bool) -> Brep {
    let to = |v: V| {
        if along_x {
            [v[2], v[0], v[1]]
        } else {
            [v[1], v[2], v[0]]
        }
    };
    let mut b = b.clone();
    for f in &mut b.faces {
        f.vertices = f.vertices.iter().map(|v| to(*v)).collect();
        (f.normal, f.origin, f.axis) = (to(f.normal), f.origin.map(to), f.axis.map(to));
    }
    for e in &mut b.edges {
        (e.a, e.b, e.mid) = (to(e.a), to(e.b), to(e.mid));
    }
    b
}

/// A drafted disc has one size, whichever way its axis lies: no upright round is made up from the
/// four points at the height of a lying axis.
#[test]
fn a_drafted_disc_on_its_edge_is_not_too_large() {
    for (r, h) in [(20.0, 8.0), (30.0, 12.0), (45.0, 12.0), (45.0, 20.0)] {
        for lean in [0.5_f64, 1.0, 3.0] {
            let low = r - h * lean.to_radians().tan();
            let around = |r: f64| -> Vec<P> { (0..4).flat_map(|k| quarter(r, k)).collect() };
            let mut s = Shape::default();
            s.round(r, band(&closed(&around(low)), &closed(&around(r)), 0.0, h));
            let mut b = s.done();
            let f = &mut b.faces[0];
            (f.axis, f.origin, f.radius, f.concave) = (None, None, None, None);
            let near = |got: V, want: V| (0..3).all(|k| (got[k] - want[k]).abs() < 1e-3);
            let d = 2.0 * r;
            // A torus with only two rings of points looks the same as a cone.
            for kind in ["cone", "torus"] {
                b.faces[0].kind = kind.into();
                for (b, want) in [
                    (b.clone(), [d, d, h]),
                    (laid(&b, true), [h, d, d]),
                    (laid(&b, false), [d, h, d]),
                ] {
                    let size = stock::full_size(&b);
                    assert!(near(size, want), "{kind} {r} {h} {lean}: {size:?}");
                    assert_eq!(stock::beside(&b), None, "{kind} {r} {h} {lean}");
                }
            }
        }
    }
}

/// A quarter of a circle in twelve steps, without its last point.
fn quarter(r: f64, k: usize) -> Vec<P> {
    let from = 90.0 * k as f64;
    let mut p = arc(r, from, from + 90.0);
    p.pop();
    p
}

/// A block with a gentle saddle on top, one face of a torus that lies on its side: its corners are at
/// one height and so on a circle, but no round goes through them.
#[test]
fn a_saddle_is_no_round_side() {
    let (x, y, r) = (15.0_f64, 40.0_f64, 400.0_f64);
    for n in [1_usize, 2, 4] {
        let at = |i: usize, to: f64| to * (i as f64 / n as f64 - 1.0);
        let up = |[a, b]: P| 20.0 + a * a / (2.0 * r) - b * b / (2.0 * r);
        let point = |i: usize, j: usize| {
            let p = [at(i, x), at(j, y)];
            [p[0], p[1], up(p)]
        };
        let cell = |i, j| {
            vec![
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ]
        };
        let cells = (0..2 * n).flat_map(|i| (0..2 * n).map(move |j| (i, j)));
        let mut s = Shape::default();
        s.round(r, cells.map(|(i, j)| cell(i, j)).collect());
        let mut b = s.done();
        let f = &mut b.faces[0];
        f.kind = "torus".into();
        (f.axis, f.origin, f.radius, f.concave) = (None, None, None, None);
        let size = stock::full_size(&b);
        assert!((size[0] - 30.0).abs() < 1e-6, "{n}: {size:?}");
        assert!((size[1] - 80.0).abs() < 1e-6, "{n}: {size:?}");
    }
}
