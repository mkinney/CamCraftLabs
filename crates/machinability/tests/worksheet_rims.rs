//! The Make it page of round parts with slots, flats and square drives, and what it says about the
//! turn of a part (CamCraftLabs#1357): the size to measure is never smaller than the part.
//! Provenance: our own tests, on parts built here.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, Sheet, make, stock, words};
use machinability::{Settings, reader};
use shapes::{P, Shape, Z, band, closed, disc, down, flats, up, walls};
use turned::turn;

/// How the line that says how to turn the part starts.
const ANGLE: &str = "This page has the part turned by ";

fn sheet(b: &Brep) -> Sheet {
    make("part", b, &Settings::default(), &Answers::default()).expect("sheet")
}

fn text(b: &Brep) -> String {
    words::text(&sheet(b), false)
}

/// The turns that the page tells, in degrees.
fn said(s: &Sheet) -> Vec<f64> {
    let lines = s.sections.iter().flat_map(|x| &x.lines);
    let after = lines.filter_map(|l| l.text.strip_prefix(ANGLE));
    after
        .map(|t| t.split(' ').next().unwrap_or("").parse().expect("a number"))
        .collect()
}

/// The points at the radius `r` from `from` to `to` degrees.
fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    let at = |k: usize| {
        (from + (to - from) * k as f64 / 12.0)
            .to_radians()
            .sin_cos()
    };
    (0..=12).map(at).map(|(s, c)| [r * c, r * s]).collect()
}

/// A disc of the radius `r`, 12 mm high, with four slots `wide` and `deep` with a round end at 0,
/// 90, 180 and 270 degrees; each arc of the rim is a face of its own. With `drive`, a square that
/// wide stands on it, its corners at the slots.
fn slotted(r: f64, wide: f64, deep: f64, drive: f64) -> Brep {
    let (h, half) = (12.0, wide / 2.0);
    let a = (half / r).asin().to_degrees();
    let quarter = |p: P, k: usize| (0..k % 4).fold(p, |[x, y], _| [-y, x]);
    let all = |p: &[P], k: usize| -> Vec<P> { p.iter().map(|p| quarter(*p, k)).collect() };
    let floor = r - deep;
    // The round end from +y to -y, and the square corners beside it.
    let end: Vec<P> = arc(half, 90.0, 270.0)
        .iter()
        .map(|p| [p[0] + floor + half, p[1]])
        .collect();
    let (mid, low, high) = (end[6], [floor, -half], [floor, half]);
    let corner = |k: usize| quarter([drive / 2.0_f64.sqrt(), 0.0], k);
    let mut s = Shape::default();
    let (mut flat, mut hub) = (Vec::new(), Vec::new());
    for k in 0..4 {
        let rim = all(&arc(r, a, 90.0 - a), k);
        let (from, to) = (quarter(end[0], k), quarter(end[12], k + 1));
        s.round(r, band(&rim, &rim, 0.0, h));
        for w in [[from, rim[0]], [rim[12], to]] {
            let (x, y) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let n = [y / x.hypot(y), -x / x.hypot(y), 0.0];
            s.plane(n, band(&w, &w, 0.0, h));
        }
        let round: Vec<P> = all(&end, k).into_iter().rev().collect();
        s.round(half, band(&round, &round, 0.0, h));
        let tail = [to, quarter(low, k + 1), quarter(high, k), from];
        flat.push([&rim[..], &tail].concat());
        for i in 0..12 {
            let beside = if i < 6 { high } else { low };
            flat.push(all(&[beside, end[i + 1], end[i]], k));
        }
        hub.extend(all(&[mid, high], k));
        hub.push(quarter(low, k + 1));
    }
    let bottom = flat.iter().chain([&hub]).map(|p| down(p, 0.0));
    s.plane([0.0, 0.0, -1.0], bottom.collect());
    let mut top: Vec<_> = flat.iter().map(|p| up(p, h)).collect();
    if drive > 0.0 {
        for k in 0..4 {
            let at = |p: P| quarter(p, k);
            top.push(up(&[corner(k), at(low), at(mid), at(high)], h));
            let next = [corner(k), at(high), quarter(low, k + 1), corner(k + 1)];
            top.push(up(&next, h));
        }
        let square: Vec<P> = (0..4).map(corner).collect();
        walls(&mut s, &square, &square, h, h + 8.0);
        s.plane(Z, vec![up(&square, h + 8.0)]);
    } else {
        top.push(up(&hub, h));
    }
    s.plane(Z, top);
    let mut b = s.done();
    let ends = b.faces.iter_mut().filter(|f| f.radius == Some(half));
    for (k, f) in ends.enumerate() {
        let [x, y] = quarter([floor + half, 0.0], k);
        (f.origin, f.concave) = (Some([x, y, 0.0]), Some(true));
    }
    b
}

/// A slot in the rim, with or without a square drive on the part, makes the part no smaller.
#[test]
fn a_disc_with_slots_has_its_full_diameter() {
    for (r, wide, deep, drive) in [
        (30.0, 14.0, 10.0, 0.0),
        (30.0, 10.0, 8.0, 0.0),
        (20.0, 8.0, 7.0, 0.0),
        (20.0, 8.0, 5.0, 12.0),
    ] {
        let b = slotted(r, wide, deep, drive);
        let want = format!("{0} x {0} mm over the sides", 2.0 * r);
        for deg in [0.0, 17.0, 20.0, 45.0, 90.0] {
            let b = turn(&b, deg);
            let s = sheet(&b);
            assert!(s.ready, "{r} {wide} {deg}: {}", text(&b));
            assert!(text(&b).contains(&want), "{r} {wide} {deg}: {}", text(&b));
            assert!(s.stock.width >= 2.0 * r, "{r} {wide} {deg}");
            assert_eq!(s.stock.length, 2.0 * r + 3.0, "{r} {wide} {deg}");
        }
    }
}

/// Over a flat the part is smaller than its round, and the page says so.
#[test]
fn a_flat_on_the_round_is_no_slot() {
    let (r, wide) = (20.0, 60.0_f64);
    let low = r * (wide / 2.0).to_radians().cos();
    for (n, across) in [(1, r + low), (2, 2.0 * low)] {
        let size = stock::full_size(&flats(2.0 * r, 12.0, 12.0, (n, wide)));
        assert!((size[0] - across).abs() < 1e-6, "{n}: {size:?}");
        assert!((size[1] - 2.0 * r).abs() < 1e-6, "{n}: {size:?}");
    }
}

/// A round part whose top is a lying round has the height of the crest, not of the points beside it.
#[test]
fn a_round_part_with_a_lying_crest_keeps_its_height() {
    let mut b = disc(40.0, 11.0);
    let mut crest = b.faces[1].clone();
    let side = 12.0 - (144.0_f64 - 16.0).sqrt();
    let at = |x: f64, y: f64| [x, y, 12.0 - side];
    crest.id = b.faces.len();
    crest.axis = Some([1.0, 0.0, 0.0]);
    crest.origin = Some([0.0; 3]);
    crest.radius = Some(12.0);
    crest.normal = Z;
    crest.vertices = vec![at(-9.0, -4.0), at(9.0, -4.0), at(9.0, 4.0), at(-9.0, 4.0)];
    crest.triangles = vec![[0, 1, 2], [0, 2, 3]];
    b.faces.push(crest);
    let size = stock::full_size(&b);
    for (k, want) in [40.0, 40.0, 12.0].into_iter().enumerate() {
        assert!((size[k] - want).abs() < 1e-6, "{size:?}");
    }
}

fn plate(o: &[P]) -> Brep {
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(o, 0.0)]);
    s.plane(Z, vec![up(o, 12.0)]);
    walls(&mut s, &closed(o)[..o.len()], o, 0.0, 12.0);
    s.done()
}

/// The turn that the page tells is the smallest one that lays the part straight.
#[test]
fn a_kite_along_y_is_not_turned_and_never_by_more_than_45_degrees() {
    let kite = plate(&[[0.0, 0.0], [20.0, 30.0], [0.0, 80.0], [-20.0, 30.0]]);
    for (deg, want) in [(0.0, vec![]), (180.0, vec![]), (17.0, vec![-17.0])] {
        assert_eq!(said(&sheet(&turn(&kite, deg))), want, "{deg}");
    }
}

/// A gusset with its inner corner cut is laid along its long side also when its legs lie along the
/// axes: the page tells the turn, and does not say that the drawing is at an angle.
#[test]
fn a_gusset_on_its_legs_is_told_the_turn_of_the_page() {
    let gusset = plate(&[[3.0, 0.0], [60.0, 0.0], [0.0, 60.0], [0.0, 3.0]]);
    let s = sheet(&gusset);
    let turn = said(&s);
    assert!(turn.len() == 1 && turn[0].abs() == 45.0, "{turn:?}");
    assert!(!words::text(&s, false).contains("at an angle"));
}

/// A page without steps that names a side of the part says how the part is turned. A pipe is round
/// all over: it is not turned, and its sides are those of the drawing.
#[test]
fn a_page_without_steps_tells_the_turn_of_its_sides() {
    for (name, want) in [
        ("parts/sheet_holes_ok", vec![-17.0]),
        ("../mold/examples/flanged-pipe", vec![]),
    ] {
        let b = reader::load(&data(&format!("{name}.brep.json"))).expect("load");
        assert_eq!(said(&sheet(&b)), Vec::<f64>::new(), "{name}");
        let s = sheet(&turn(&b, 17.0));
        assert!(!s.ready, "{name}");
        assert!(words::text(&s, false).contains("side in the drawing"));
        assert_eq!(said(&s), want, "{name}");
    }
}
