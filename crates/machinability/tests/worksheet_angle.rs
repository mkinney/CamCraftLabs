//! The Make it page does not depend on how the part is turned about the vertical axis
//! (CamCraftLabs#1357): the bar, the sizes to measure and the steps are those of the straight part,
//! and so is the advice to cut the part from plate.
//! Provenance: our own tests, on our own parts and on plates built here.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, Sheet, make, stock, words};
use machinability::{Settings, analyze, reader};
use shapes::{P, Shape, Z, band, block, closed, down, rect, up, walls};
use turned::turn;

const TURNS: [f64; 6] = [0.0, 17.0, 30.0, 45.0, 90.0, -20.0];
/// How the line that says how to turn the part starts.
const ANGLE: &str = "This page has the part turned by ";

fn sheet(b: &Brep) -> Sheet {
    make("part", b, &Settings::default(), &Answers::default()).expect("sheet")
}

/// How far the page says to turn the part, in degrees; 0 when it says nothing.
fn said(s: &Sheet) -> f64 {
    let lines = s.sections.iter().flat_map(|x| &x.lines);
    let mut lines = lines.filter(|l| l.text.starts_with(ANGLE));
    lines.next().map_or(0.0, |l| {
        let (_, rest) = l.text.split_once("turned by ").expect("angle");
        let (angle, _) = rest.split_once(" degrees").expect("degrees");
        angle.parse().expect("a number")
    })
}

/// The page without the line that says how to turn the part.
fn rest(s: &Sheet) -> String {
    let text = words::text(s, false);
    let kept = text.lines().filter(|l| !l.trim().starts_with(ANGLE));
    kept.collect::<Vec<_>>().join("\n")
}

fn stored(name: &str) -> Brep {
    reader::load(&data(&format!("{name}.brep.json"))).expect("load")
}

/// The outline `o` as a plate `h` thick, with the opening `i` through it when it has points.
fn prism(o: &[P], i: &[P], h: f64) -> Brep {
    let mut s = Shape::default();
    if i.is_empty() {
        s.plane([0.0, 0.0, -1.0], vec![down(o, 0.0)]);
        s.plane(Z, vec![up(o, h)]);
    } else {
        let (o, i) = (closed(o), closed(i));
        let quads = (1..o.len()).map(|k| [o[k - 1], o[k], i[k], i[k - 1]]);
        let (low, high) = quads.map(|q| (down(&q, 0.0), up(&q, h))).unzip();
        s.plane([0.0, 0.0, -1.0], low);
        s.plane(Z, high);
        let back: Vec<P> = i[..i.len() - 1].iter().rev().copied().collect();
        walls(&mut s, &back, &back, 0.0, h);
    }
    walls(&mut s, o, o, 0.0, h);
    s.done()
}

#[test]
fn a_plate_at_an_angle_has_the_bar_and_the_sizes_of_the_straight_one() {
    let b = block(90.0, 60.0, 12.0, 0.0);
    let straight = sheet(&b);
    assert!(straight.ready);
    for deg in TURNS {
        let s = sheet(&turn(&b, deg));
        assert!(s.ready, "{deg}");
        assert_eq!(s.stock.bar_in, Some([1.0, 2.5]), "{deg}");
        assert_eq!(s.stock.length, 93.0, "{deg}");
        let text = rest(&s);
        assert!(
            text.contains(": 90 x 60 mm over the sides"),
            "{deg}: {text}"
        );
    }
    let turns = [17.0, 30.0, -20.0].map(|deg| said(&sheet(&turn(&b, deg))));
    assert_eq!(turns, [-17.0, -30.0, 20.0]);
    assert_eq!(said(&straight), 0.0);
    // A quarter turn lies straight too.
    assert_eq!(said(&sheet(&turn(&b, 90.0))), 0.0);
}

#[test]
fn the_whole_page_is_the_one_of_the_straight_part() {
    let all = [
        "make-it/bracket",
        "make-it/spacer_block",
        "make-it/soft_jaw",
        "make-it/cover",
        "parts/cross_holes",
        "parts/through_holes",
        "parts/deep_hole",
    ];
    for name in all {
        let b = stored(name);
        let straight = sheet(&b);
        assert!(straight.ready, "{name}");
        for deg in [17.0, 30.0, -20.0] {
            let s = sheet(&turn(&b, deg));
            assert_eq!(rest(&s), rest(&straight), "{name} at {deg}");
            assert!((said(&s) + deg).abs() < 0.006, "{name} at {deg}");
        }
        // At 45 degrees either of two sides may be the front, so only the names of sides differ.
        let s = sheet(&turn(&b, 45.0));
        assert_eq!(s.stock.bar_in, straight.stock.bar_in, "{name}");
        assert_eq!(s.stock.length, straight.stock.length, "{name}");
        let steps = |s: &Sheet| {
            let lines = s.sections.iter().flat_map(|x| x.lines.clone());
            let steps = lines.filter(|l| l.step.is_some());
            steps.map(|l| l.text).collect::<Vec<_>>()
        };
        assert_eq!(steps(&s), steps(&straight), "{name}");
    }
}

/// Turned as the page says, the part lies straight and the page says nothing more about it.
#[test]
fn the_angle_of_the_page_makes_the_part_straight() {
    let b = stored("make-it/spacer_block");
    for deg in [12.5, 45.0, 63.0, 171.0] {
        let b = turn(&b, deg);
        let angle = said(&sheet(&b));
        assert!(angle != 0.0 && angle.abs() <= 45.0, "{deg}: {angle}");
        assert_eq!(said(&sheet(&turn(&b, angle))), 0.0, "{deg}: {angle}");
    }
}

/// What stops the part is told with the place that it has in the drawing.
#[test]
fn a_finding_keeps_the_place_of_the_drawing() {
    let b = turn(&stored("parts/sharp_corner"), 30.0);
    let s = sheet(&b);
    assert!(!s.ready);
    let mut settings = Settings::default();
    settings.directions = machinability::settings::parse_directions("6").expect("six sides");
    settings.directions = settings
        .directions
        .iter()
        .map(|d| turned::about_z(*d, 30.0))
        .collect();
    let a = analyze("part", &b, &settings).expect("analysis");
    let sharp = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MACH-SHARP-CORNER");
    let what = &sharp.expect("sharp corner").what;
    let first = s
        .sections
        .iter()
        .find(|x| x.id == "fix_first")
        .expect("section");
    assert!(
        first.lines.iter().any(|l| l.text.contains(what)),
        "{what}: {first:?}"
    );
}

/// A knob has no flat side: the notches in its round make it no smaller at any turn.
#[test]
fn a_round_part_has_its_full_size_at_every_turn() {
    let b = stored("make-it/knob");
    for deg in [0.0, 17.0, 22.5, 45.0, 100.0] {
        let s = sheet(&turn(&b, deg));
        assert!(rest(&s).contains("40 x 40 mm over the sides"), "{deg}");
        assert_eq!(rest(&s), rest(&sheet(&b)), "{deg}");
        assert_eq!(said(&s), 0.0, "{deg}");
    }
}

/// Two shallow curves of a large circle: the part is no round of that circle.
#[test]
fn a_lens_is_not_as_large_as_the_circle_of_its_curve() {
    let (r, half) = (100.0_f64, 17.0_f64);
    let edge = r * half.to_radians().cos();
    let right: Vec<P> = (0..=8)
        .map(|k| (half * (k as f64 / 4.0 - 1.0)).to_radians().sin_cos())
        .map(|(s, c)| [r * c, r * s])
        .collect();
    let left: Vec<P> = right
        .iter()
        .rev()
        .map(|p| [2.0 * edge - p[0], p[1]])
        .collect();
    let mut s = Shape::default();
    let all = [&right[..], &left[1..8]].concat();
    s.plane([0.0, 0.0, -1.0], vec![down(&all, 0.0)]);
    s.plane(Z, vec![up(&all, 10.0)]);
    s.round(r, band(&right, &right, 0.0, 10.0));
    s.round(r, band(&left, &left, 0.0, 10.0));
    let size = stock::full_size(&s.done());
    let want = [2.0 * (r - edge), 2.0 * r * half.to_radians().sin(), 10.0];
    for k in 0..3 {
        assert!((size[k] - want[k]).abs() < 0.01, "{size:?} {want:?}");
    }
}

#[test]
fn the_advice_to_cut_it_from_plate_does_not_turn_with_the_part() {
    let gusset = prism(&[[0.0, 0.0], [60.0, 0.0], [0.0, 60.0]], &[], 12.0);
    let frame = prism(&rect(80.0, 60.0), &rect(50.0, 30.0), 15.0);
    for (name, b, size) in [
        ("gusset", gusset, [12.0, 60.0, 60.0]),
        ("frame", frame, [15.0, 60.0, 80.0]),
    ] {
        for k in 0..36 {
            let deg = 5.0 * k as f64 + if k % 2 == 0 { 0.0 } else { 0.3 };
            let a = analyze("part", &turn(&b, deg), &Settings::default()).expect("analysis");
            let plate = a.other_ways.iter().find(|w| w.id == "plate");
            let found = plate.unwrap_or_else(|| panic!("{name} at {deg}: no plate"));
            assert_eq!(found.size, Some(size), "{name} at {deg}");
        }
    }
}
