//! What the Make it page says about slits, small end mills, holes that start lower than the top and a
//! chuck (CamCraftLabs#1350).
//! Provenance: our own tests, on our own parts and on parts built here; the depths are worked out by
//! hand.

mod common;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::worksheet::{Answers, Sheet, make, words};
use machinability::{Settings, reader};
use posts::{circle, near_wall, square_ring};
use shapes::{P, Shape, Z, band, closed, rect, up, walls};

fn stored(name: &str) -> Brep {
    reader::load(&data(&format!("{name}.brep.json"))).expect("load")
}

fn sheet(b: &Brep) -> Sheet {
    make("part", b, &Settings::default(), &Answers::default()).expect("sheet")
}

fn text(b: &Brep) -> String {
    words::text(&sheet(b), false)
}

/// The part with every height times `k`; its upright walls stay upright.
fn lower(mut b: Brep, k: f64) -> Brep {
    b.volume *= k;
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(|v| v[2] *= k);
        if let Some(o) = &mut f.origin {
            o[2] *= k;
        }
        if f.normal[2].abs() < 0.5 {
            f.area *= k;
        }
    }
    for e in &mut b.edges {
        for v in [&mut e.a, &mut e.b, &mut e.mid] {
            v[2] *= k;
        }
    }
    b
}

/// The slit of the collar is 4 mm wide and has no floor. Only the 1/8 in end mill gets in, and it
/// cuts 12.7 mm deep at most: the collar of 15 mm is too high for it, one of 10 mm is not.
#[test]
fn a_slit_without_a_floor_is_cut_or_stops_the_page() {
    let collar = stored("other-ways/split_collar");
    let s = sheet(&collar);
    let page = words::text(&s, false);
    assert!(!s.ready, "{page}");
    assert!(page.contains("1/8 in (3.2 mm) end mill"), "{page}");
    assert!(page.contains("would have to cut 16 mm deep"), "{page}");

    let low = lower(collar, 10.0 / 15.0);
    let s = sheet(&low);
    let page = words::text(&s, false);
    assert!(s.ready, "{page}");
    assert!(
        page.contains("Cut the opening through with the 1/8 in (3.2 mm) end mill"),
        "{page}"
    );
    // The outline is still cut with the strong one.
    assert!(
        page.contains("Cut the outline with the 1/4 in (6.3 mm) end mill")
            || page.contains("Cut the outline with the 1/4 in (6.4 mm) end mill"),
        "{page}"
    );
}

/// The round corner beside the step is 6 mm wide, and its opening is 16 mm deep: 16.5 mm for an end
/// mill of 3.2 mm.
#[test]
fn an_opening_too_deep_for_the_small_end_mill_stops_the_page() {
    let s = sheet(&stored("parts/cross_holes"));
    let page = words::text(&s, false);
    assert!(!s.ready, "{page}");
    assert!(page.contains("would have to cut 17 mm deep"), "{page}");
    assert!(!page.contains("too high for this page"), "{page}");
}

/// The same part from two programs; one file has no edge between the hole and the bottom. The tip:
/// 20 + 0.3 x 6.3 + 1.
#[test]
fn a_through_hole_is_through_in_both_files() {
    for name in ["parts/odd_hole", "solidcraft/odd_hole"] {
        let page = text(&stored(name));
        assert!(page.contains("tip is 22.9 mm below"), "{name}: {page}");
        assert!(!page.contains("drill 13.87 mm"), "{name}: {page}");
    }
}

/// A plate 60 x 40 x 20 with a hole `wide` across and 10 mm deep, then a step down to a hole
/// `narrow` across that goes through: the cone that a drill of 118 degrees leaves, or a flat step
/// in a file that has no edge between the wide hole and the step.
fn stepped_hole(wide: f64, narrow: f64, cone: bool) -> Brep {
    let (o, w, n) = (rect(60.0, 40.0), circle(wide / 2.0), circle(narrow / 2.0));
    let back = |c: &[P]| -> Vec<P> { closed(c).into_iter().rev().collect() };
    let drop = if cone {
        (wide - narrow) / 2.0 / 59f64.to_radians().tan()
    } else {
        0.0
    };
    let mut s = Shape::default();
    let bottom = square_ring(&o, &n).into_iter();
    let bottom = bottom.map(|p| up(&p, 0.0).into_iter().rev().collect());
    s.plane([0.0, 0.0, -1.0], bottom.collect());
    walls(&mut s, &o, &o, 0.0, 20.0);
    s.plane(Z, square_ring(&o, &w).iter().map(|p| up(p, 20.0)).collect());
    s.round(wide / 2.0, band(&back(&w), &back(&w), 10.0, 20.0));
    let step = band(&back(&n), &back(&w), 10.0 - drop, 10.0);
    s.round(wide / 2.0, step);
    s.round(narrow / 2.0, band(&back(&n), &back(&n), 0.0, 10.0 - drop));
    let mut b = s.done();
    // The bottom, four sides and the top come before the hole.
    let (hole, step, small) = (6, 7, 8);
    for f in [hole, small] {
        b.faces[f].concave = Some(true);
    }
    b.faces[step].radius = None;
    b.faces[step].concave = None;
    if cone {
        b.faces[step].kind = "cone".into();
    } else {
        b.faces[step].kind = "plane".into();
        b.faces[step].normal = Z;
        b.faces[step].axis = None;
        b.edges.retain(|e| !e.faces.contains(&step));
    }
    b
}

/// The hole under the step is wider than 0.9 of the one over it, so no ray round the axis meets
/// the step. Drilled through with the wide drill, the narrow hole is gone.
#[test]
fn a_hole_over_one_a_little_narrower_stops_at_the_step() {
    let sizes = [
        (8.0, 7.5, true),
        (6.6, 6.0, true),
        (10.2, 9.5, true),
        (12.0, 11.0, true),
        (10.5, 9.8, false),
    ];
    for (wide, narrow, cone) in sizes {
        let page = text(&stepped_hole(wide, narrow, cone));
        let want = format!("Holes of {wide} mm (1 x): drill 10 mm deep");
        assert!(page.contains(&want), "{wide} over {narrow}: {page}");
    }
}

/// A block 80 x 50 x 20 with a round pocket 30 mm wide and 10 mm deep, and in its floor a blind hole
/// `d` wide and 5 mm deep.
fn hole_in_a_pocket(d: f64) -> Brep {
    let mut b = near_wall((80.0, 50.0, 20.0), (30.0, 10.0), (d, -5.0), 6.0);
    b.faces[8].concave = Some(true);
    b
}

#[test]
fn a_hole_in_the_floor_of_a_pocket_counts_from_the_top() {
    let drilled = text(&hole_in_a_pocket(4.5));
    let want = "drill until the hole is 15 mm deep, counted from the top";
    assert!(drilled.contains(want), "{drilled}");
    assert!(!drilled.contains("drill 5 mm deep"), "{drilled}");
    // A wide one is milled, and says the same.
    let milled = text(&hole_in_a_pocket(14.0));
    let want = "until they are 15 mm deep, counted from the top";
    assert!(milled.contains(want), "{milled}");
    assert!(milled.contains("mill them 10 mm deep"), "{milled}");
}

/// A round part is turned over into a chuck: the page says so before anything is bought.
#[test]
fn a_chuck_is_named_before_the_start() {
    let named = |b: &Brep| {
        let s = sheet(b);
        assert!(s.ready, "{}", words::text(&s, false));
        let start = s.sections.iter().find(|x| x.id == "start");
        let lines = &start.expect("start").lines;
        lines.iter().any(|l| l.text.contains("needs a chuck"))
    };
    assert!(named(&lower(
        stored("other-ways/split_collar"),
        10.0 / 15.0
    )));
    assert!(!named(&stored("make-it/bracket")));
}
