//! Round parts, holes and the grip in the ways to hold (CamCraftLabs#1084): a round foot is no
//! reason for MACH-HOLD, a flat on a round bar is cut, two blind holes are no through hole, and a
//! part that is too thin to grip gets no jaws.

mod common;
#[path = "common/shapes.rs"]
mod shapes;

use common::{data, transform};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup, hold};
use machinability::{Analysis, Settings, analyze, holdways, reader};

const UP: V = [0.0, 0.0, 1.0];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn rate(b: &Brep) -> Analysis {
    analyze("part", b, &Settings::default()).expect("analyze")
}

fn has(a: &Analysis, rule: &str) -> bool {
    a.report.findings.iter().any(|f| f.rule_id == rule)
}

fn ids(a: &Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

fn turned(b: &Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    transform(
        b,
        |p| [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]],
        false,
    )
}

/// A disc stands on its full round bottom, whatever is milled in its top. The mesh of the bottom
/// is a polygon inside the circle, and the arcs above it are divided at other angles.
#[test]
fn a_disc_with_a_flat_or_a_slot_stands_on_its_bottom() {
    for d in [10.0, 16.0, 25.0, 30.0, 32.0, 40.0, 63.0, 100.0] {
        let parts = [
            ("plain", shapes::disc(d, 12.0)),
            ("flat", shapes::flats(d, 12.0, 6.0, (1, 91.0))),
            ("two flats", shapes::flats(d, 12.0, 6.0, (2, 91.0))),
            ("slot", shapes::slotted(d, 12.0, 4.0)),
            ("knob", shapes::knob(d, d, 1.0)),
        ];
        for (name, b) in &parts {
            for degrees in [0.0, 3.0, 11.0, 45.0] {
                let b = turned(b, degrees);
                let a = rate(&b);
                assert!(!has(&a, "MACH-HOLD"), "{name} D{d} at {degrees}");
                assert_ne!(a.setup_plan[0].hold, Hold::None, "{name} D{d}");
                // Two such flats leave less than 300 degrees: no round stock.
                if !["knob", "two flats"].contains(name) {
                    assert!(ids(&a, 0).contains(&"chuck_collet"), "{name} D{d}");
                }
            }
        }
    }
}

/// The arcs give no room that is not there: a head that hangs over its foot, or a foot narrower
/// than the grip, is still found.
#[test]
fn a_part_that_overhangs_its_round_foot_is_still_found() {
    for d in [10.0, 25.0, 40.0] {
        for (wide, lean) in [(1.01, 0.1), (1.2, 1.0), (1.5, 1.0)] {
            for degrees in [0.0, 11.0, 45.0] {
                let b = turned(&shapes::knob(d, d * wide, lean), degrees);
                assert_eq!(
                    hold(&b, &Mesh::from_brep(&b), UP, &[], 3.0, 101.6),
                    Hold::None,
                    "D{d} x {wide} at {degrees}"
                );
            }
        }
    }
    let narrow = shapes::flats(2.98, 12.0, 6.0, (1, 91.0));
    assert_eq!(
        hold(&narrow, &Mesh::from_brep(&narrow), UP, &[], 3.0, 101.6),
        Hold::None
    );
    let enough = shapes::flats(3.0, 12.0, 6.0, (1, 91.0));
    assert_eq!(
        hold(&enough, &Mesh::from_brep(&enough), UP, &[], 3.0, 101.6),
        Hold::Seat { face: 0 }
    );
}

/// These parts lie on their left side, and the boss or the logo on their top hangs over the edge of
/// that side: a box along the edges of the side does not hold it, one at another angle would.
#[test]
fn a_boss_that_hangs_over_a_square_side_is_still_found() {
    let right = Settings {
        directions: vec![[1.0, 0.0, 0.0]],
        machine_stock_faces: true,
        ..Settings::default()
    };
    for name in ["machinability_demo", "spline_logo"] {
        for degrees in [0.0, 20.0, 45.0] {
            let (s, c) = f64::to_radians(degrees).sin_cos();
            let about_x = |p: V| [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c];
            let straight = analyze(name, &part(name), &right).expect("analyze");
            assert!(has(&straight, "MACH-HOLD"), "{name}");
            let cut = &straight.setup_plan[0].faces;
            let b = transform(&part(name), about_x, false);
            let on = hold(
                &b,
                &Mesh::from_brep(&b),
                right.directions[0],
                cut,
                3.0,
                101.6,
            );
            assert_eq!(on, Hold::None, "{name} at {degrees}");
        }
    }
}

/// The flat of a D shaft lies on the box round the part, but the stock is round: the plan cuts it.
#[test]
fn a_flat_along_a_round_bar_is_cut_and_no_chuck_closes_where_it_is_cut() {
    for degrees in [0.0, 90.0] {
        let b = turned(&shapes::flats(30.0, 60.0, 60.0, (1, 45.0)), degrees);
        let a = rate(&b);
        let flat = b
            .faces
            .iter()
            .find(|f| f.kind == "plane" && f.normal[2].abs() < 0.5)
            .expect("the flat");
        assert_eq!(a.setup_plan[0].faces, [flat.id], "{}", a.setup_plan_text);
        assert!(!has(&a, "MACH-HOLD"));
        for way in ["chuck_collet", "v_jaw", "vise"] {
            assert!(!ids(&a, 0).contains(&way), "{:?}", ids(&a, 0));
        }
    }
    // Two flats: they are cut, so the jaws do not close on them.
    let a = rate(&shapes::flats(30.0, 60.0, 60.0, (2, 25.0)));
    assert_eq!(a.setup_plan[0].faces.len(), 2);
    assert!(!matches!(a.setup_plan[0].hold, Hold::Vise { .. }));
    assert!(!has(&a, "MACH-HOLD"));
    // A flat that stops 40 mm over the bottom leaves the round face to the chuck.
    let a = rate(&shapes::flats(30.0, 60.0, 20.0, (1, 45.0)));
    assert_eq!(ids(&a, 0)[..2], ["chuck_collet", "v_jaw"]);
}

fn setup(z: f64, faces: &[usize]) -> Setup {
    Setup {
        side: if z > 0.0 { "top" } else { "bottom" }.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::None,
    }
}

/// `through_holes` with each hole as two blind ones, 4 mm deep from both sides of the 10 mm plate.
fn blind_from_both_sides() -> Brep {
    let mut b = part("through_holes");
    let (lo, hi) = b.bbox();
    for id in 6..=9 {
        let wall = b.faces[id].clone();
        let level = |v: V, top: bool| match (v[2] > (lo[2] + hi[2]) / 2.0, top) {
            (true, false) => [v[0], v[1], lo[2] + 4.0],
            (false, true) => [v[0], v[1], hi[2] - 4.0],
            _ => v,
        };
        b.faces[id].vertices = wall.vertices.iter().map(|v| level(*v, false)).collect();
        b.faces[id].area *= 0.4;
        let mut upper = wall.clone();
        upper.id = b.faces.len();
        upper.area *= 0.4;
        upper.vertices = wall.vertices.iter().map(|v| level(*v, true)).collect();
        for e in b.edges.iter_mut().filter(|e| e.faces.contains(&id)) {
            if e.mid[2] > hi[2] - 1e-6 {
                e.faces.iter_mut().for_each(|f| {
                    if *f == id {
                        *f = upper.id;
                    }
                });
            }
        }
        b.faces.push(upper);
        // The two floors: a fan over the ring of the wall.
        for (z, normal) in [(lo[2] + 4.0, -1.0), (hi[2] - 4.0, 1.0)] {
            let o = wall.origin.expect("the axis");
            let mut ring: Vec<V> = wall.vertices.iter().map(|v| [v[0], v[1], z]).collect();
            let angle = |v: &V| (v[1] - o[1]).atan2(v[0] - o[0]);
            ring.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
            ring.dedup_by(|a, b| (angle(a) - angle(b)).abs() < 1e-6);
            let n = ring.len();
            ring.push([o[0], o[1], z]);
            let mut floor = b.faces[0].clone();
            floor.id = b.faces.len();
            floor.normal = [0.0, 0.0, normal];
            floor.origin = Some([o[0], o[1], z]);
            floor.area = std::f64::consts::PI * 9.0;
            floor.triangles = (0..n)
                .map(|i| {
                    let j = (i + 1) % n;
                    if normal > 0.0 { [n, i, j] } else { [n, j, i] }
                })
                .collect();
            floor.vertices = ring;
            b.faces.push(floor);
        }
    }
    b
}

fn second(b: &Brep, plan: &[Setup]) -> Vec<holdways::Way> {
    let all = holdways::advices(b, &Mesh::from_brep(b), plan, &Settings::default());
    all.expect("advices").pop().expect("a setup")
}

/// Two blind holes on one line are read as one hole, but no screw goes through the wall between.
#[test]
fn blind_holes_from_both_sides_take_no_screws() {
    let b = blind_from_both_sides();
    let all: Vec<usize> = (6..b.faces.len()).collect();
    let ways = second(&b, &[setup(1.0, &all), setup(-1.0, &[1])]);
    assert!(ways.iter().all(|w| w.id != "own_holes"), "{ways:?}");
    // The real through holes take them, and the reason gives their size.
    let b = part("through_holes");
    let ways = second(&b, &[setup(1.0, &[6, 7, 8, 9]), setup(-1.0, &[1])]);
    let screws = ways.iter().find(|w| w.id == "own_holes").expect("screws");
    assert!(
        screws.reason.contains("the smallest D6.0 mm"),
        "{}",
        screws.reason
    );
}

/// MACH-THIN-PART says that the part is too thin to grip: then neither the plan nor the advice
/// puts it between jaws, also when it is thinner by less than the tolerance of the sizes.
#[test]
fn a_part_that_is_too_thin_to_grip_gets_no_jaws() {
    for (thick, thin) in [(2.99, true), (2.9995, true), (3.0, false), (3.0005, false)] {
        let b = transform(
            &part("low_plate"),
            |p| [p[0], p[1], p[2] * thick / 12.0],
            false,
        );
        let mut b = b;
        for (f, old) in b.faces.iter_mut().zip(&part("low_plate").faces) {
            f.normal = old.normal;
        }
        let a = rate(&b);
        assert_eq!(has(&a, "MACH-THIN-PART"), thin, "{thick}");
        let vise = matches!(a.setup_plan[0].hold, Hold::Vise { .. });
        assert_eq!(vise, !thin, "{thick}: {}", a.setup_plan_text);
        for way in ["vise", "step_jaws"] {
            assert_eq!(ids(&a, 0).contains(&way), !thin, "{thick}: {way}");
        }
        assert!(!has(&a, "MACH-HOLD"), "{thick}");
    }
    // A bar 3 mm across lies between the jaws by its ends. Its mesh is a little thinner than the
    // bar: that is no reason to say that nothing holds it.
    let bar = turned(&shapes::flats(3.0, 12.0, 12.0, (2, 91.0)), 45.0);
    let height = machinability::sizes::extent(&bar, [1.0, 0.0, 0.0]);
    assert!(height < 3.0 - 1e-6 && height > 2.999, "{height}");
    assert_eq!(
        hold(
            &bar,
            &Mesh::from_brep(&bar),
            [1.0, 0.0, 0.0],
            &[1],
            3.0,
            101.6
        ),
        Hold::Vise { faces: [0, 2] }
    );
}
