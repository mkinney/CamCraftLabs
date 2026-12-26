//! The size to measure of parts that are only partly round (CamCraftLabs#1357): a fork ends at its
//! tips, and a round counts with its full diameter only where that can be measured.
//! Provenance: our own tests, on parts built here.

#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, make, stock, words};
use shapes::{P, Shape, Z, band, down, rect, up, walls};
use turned::turn;

const H: f64 = 12.0;

/// The points at the radius `r` from `from` to `to` degrees.
fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    let at = |k: usize| (from + (to - from) * k as f64 / 12.0).to_radians();
    (0..=12)
        .map(|k| [r * at(k).cos(), r * at(k).sin()])
        .collect()
}

/// A plate along X with round ends of the radius `r`, their middles `c` from the middle of the
/// plate, and in the first `slots` ends an open slot `wide` and `deep` with a round floor. Each arc
/// of a slotted end is a face of its own.
fn fork([c, r, wide, deep]: [f64; 4], slots: usize) -> Brep {
    let half = wide / 2.0;
    let mut s = Shape::default();
    let mut flat = vec![rect(2.0 * c, 2.0 * r)];
    // The middle of each round face, and whether it is hollow.
    let mut mids = Vec::new();
    for (k, sx) in [1.0, -1.0].into_iter().enumerate() {
        let slot = k < slots;
        // All from the middle of the round end: where it ends, and the middle of the slot's round.
        let end = if slot {
            (r * r - half * half).sqrt()
        } else {
            r
        };
        let floor = r - deep + half;
        let mut xs: Vec<f64> = arc(r, 0.0, 90.0).iter().map(|p| p[0].abs()).collect();
        if slot {
            xs.extend(arc(half, 90.0, 180.0).iter().map(|p| p[0] + floor));
        }
        xs.retain(|x| *x < end - 1e-6 && *x > 1e-6);
        xs.extend([0.0, end]);
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let outside = |x: f64| (r * r - x * x).max(0.0).sqrt();
        let inside = |x: f64| match x - floor {
            _ if !slot => 0.0,
            d if d < -half => 0.0,
            d => (half * half - d.min(0.0).powi(2)).max(0.0).sqrt(),
        };
        let mut hollow = Vec::new();
        let mut round = Vec::new();
        for sy in [1.0, -1.0] {
            let order = |mut p: Vec<P>, back: bool| {
                if back == (sx * sy > 0.0) {
                    p.reverse();
                }
                p
            };
            let at = |x: f64, y: f64| [sx * (c + x), sy * y];
            let out = order(xs.iter().map(|x| at(*x, outside(*x))).collect(), true);
            round.push(band(&out, &out, 0.0, H));
            for w in xs.windows(2) {
                let mut p = vec![at(w[0], inside(w[0])), at(w[1], inside(w[1]))];
                p.extend([at(w[1], outside(w[1])), at(w[0], outside(w[0]))]);
                p.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6);
                flat.push(order(p, false));
            }
            let line = |from: f64, to: f64| {
                let part = xs.iter().filter(|x| **x > from - 1e-6 && **x < to + 1e-6);
                order(part.map(|x| at(*x, inside(*x))).collect(), false)
            };
            if slot {
                let wall = line(floor, end);
                s.plane([0.0, -sy, 0.0], band(&wall, &wall, 0.0, H));
                let bend = line(floor - half, floor);
                hollow.extend(band(&bend, &bend, 0.0, H));
            }
        }
        if slot {
            for one in round {
                s.round(r, one);
                mids.push((sx * c, false));
            }
            s.round(half, hollow);
            mids.push((sx * (c + floor), true));
        } else {
            s.round(r, round.concat());
            mids.push((sx * c, false));
        }
    }
    for (n, y) in [(-1.0, -r), (1.0, r)] {
        let side = [[n * c, y], [-n * c, y]];
        s.plane([0.0, n, 0.0], band(&side, &side, 0.0, H));
    }
    let bottom = flat.iter().map(|p| down(p, 0.0)).collect();
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane(Z, flat.iter().map(|p| up(p, H)).collect());
    let mut b = s.done();
    let rounds = b.faces.iter_mut().filter(|f| f.radius.is_some());
    for (f, (x, concave)) in rounds.zip(mids) {
        (f.origin, f.concave) = (Some([x, 0.0, 0.0]), Some(concave));
    }
    b
}

/// The page asks for the length over the tips, not for the round that the slot took away.
#[test]
fn a_fork_is_as_long_as_its_tips() {
    for (sizes, slots, want) in [
        ([30.0, 20.0, 14.0, 15.0], 0, "100 x 40"),
        ([30.0, 20.0, 14.0, 15.0], 1, "98.73 x 40"),
        ([30.0, 20.0, 20.0, 18.0], 1, "97.32 x 40"),
        ([30.0, 20.0, 26.0, 20.0], 1, "95.2 x 40"),
        ([30.0, 20.0, 26.0, 20.0], 2, "90.4 x 40"),
        ([25.0, 15.0, 10.0, 12.0], 1, "79.14 x 30"),
    ] {
        let b = fork(sizes, slots);
        for deg in [0.0, 17.0, 45.0, 90.0, 180.0] {
            let b = turn(&b, deg);
            let s = make("part", &b, &Settings::default(), &Answers::default()).expect("sheet");
            let text = words::text(&s, false);
            assert!(s.ready, "{sizes:?} {slots} {deg}: {text}");
            let want = format!(": {want} mm over the sides");
            assert!(text.contains(&want), "{sizes:?} {slots} {deg}: {text}");
        }
    }
}

/// The round side of a part, each arc (from, to, in degrees) a face of its own.
fn rim(r: f64, arcs: &[[f64; 2]]) -> Shape {
    let mut s = Shape::default();
    for [from, to] in arcs {
        let p = arc(r, *from, *to);
        s.round(r, band(&p, &p, 0.0, H));
    }
    s
}

/// With three wide hollows no direction of the round measures its full diameter; with two or four
/// that lie opposite each other one does.
#[test]
fn a_round_counts_where_its_diameter_can_be_measured() {
    let size = |s: Shape| stock::full_size(&s.done());
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let lobes = [[40.0, 80.0], [160.0, 200.0], [280.0, 320.0]];
    let three = size(rim(30.0, &lobes));
    let (x, y) = (40.0_f64.to_radians().cos(), 80.0_f64.to_radians().sin());
    assert!(near(three[0], 30.0 + 30.0 * x), "{three:?}");
    assert!(near(three[1], 60.0 * y), "{three:?}");
    let two = size(rim(20.0, &[[30.0, 150.0], [210.0, 330.0]]));
    assert!(near(two[0], 40.0) && near(two[1], 40.0), "{two:?}");
}

/// A round with a slot in one side and a flat opposite: nothing measures from the flat to the round
/// that the slot took away, so the size ends at the edges of the slot.
#[test]
fn a_slot_opposite_a_flat_ends_at_its_edges() {
    let half = 8.0_f64;
    let edge = (half / 20.0).asin().to_degrees();
    for flat_is_left in [true, false] {
        let s = if flat_is_left { 1.0 } else { -1.0 };
        let start = if flat_is_left { 0.0 } else { 180.0 };
        let mut b = rim(
            20.0,
            &[
                [start + edge, start + 150.0],
                [start + 210.0, start + 360.0 - edge],
            ],
        );
        let x = -s * 20.0 * 30.0_f64.to_radians().cos();
        let line = [[x, s * 10.0], [x, -s * 10.0]];
        b.plane([-s, 0.0, 0.0], band(&line, &line, 0.0, H));
        let size = stock::full_size(&b.done());
        let want = (400.0 - half * half).sqrt() - s * x;
        assert!((size[0] - want).abs() < 1e-6, "{size:?}, not {want}");
        assert!((size[1] - 40.0).abs() < 1e-6, "{size:?}");
    }
}

/// The head of an open wrench is round on both sides of its mouth, but its arm goes on at the other
/// end: the length is that from the tips of the mouth to the end of the arm.
#[test]
fn a_wrench_is_as_long_as_its_tips() {
    let mut s = rim(20.0, &[[30.0, 150.0], [210.0, 330.0]]);
    let arm: Vec<P> = rect(80.0, 20.0)
        .iter()
        .map(|p| [p[0] - 40.0, p[1]])
        .collect();
    walls(&mut s, &arm, &arm, 0.0, H);
    let size = stock::full_size(&s.done());
    let tips = 20.0 * 30.0_f64.to_radians().cos();
    assert!((size[0] - 80.0 - tips).abs() < 1e-6, "{size:?}");
    assert!((size[1] - 40.0).abs() < 1e-6, "{size:?}");
}
