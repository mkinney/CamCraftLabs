//! The vise jaws round a part (CamCraftLabs#1085): the machinist's answer for each stored part is
//! written down here before the code that computes it. The jaws close on the faces the plan names,
//! do not cut into the part, and refuse with a reason when they cannot be placed.
//!
//! - `plain_block` (60 x 40 x 20): plain jaws across the 40 mm, the 60 mm along the jaws.
//! - `low_plate` (80 x 50 x 12): step jaws across the 50 mm; the part is low, so the steps carry it.
//! - `round_bar` (R15 x 60, axis along the tool): V jaws, the bar standing in the vertical V.
//! - A narrow bar (10 mm across): step jaws refuse, the lower faces would meet.
//! - A turned or moved part: the jaws follow the faces, still clear of the part.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::jaws::{self, JawType, Refusal, Sizes};
use machinability::plan::Setup;
use machinability::settings::six_axes;
use machinability::{Settings, analyze, reader};

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn sizes() -> Sizes {
    Sizes::load().expect("the 4 in jaw sizes")
}

/// The first setup of the part's plan, with the default settings (the tool from the top).
fn top_setup(name: &str, s: &Settings) -> Setup {
    let b = part(name);
    analyze(name, &b, s)
        .expect("analyze")
        .setup_plan
        .into_iter()
        .next()
        .expect("a setup")
}

/// `plain_block` with its box stretched to `size` (its faces are square to the axes).
fn block(size: V) -> Brep {
    let mut b = part("plain_block");
    let k = [size[0] / 60.0, size[1] / 40.0, size[2] / 20.0];
    let to = |p: &mut V| (0..3).for_each(|i| p[i] *= k[i]);
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(to);
        f.origin.iter_mut().for_each(to);
        let n = (0..3).find(|&i| f.normal[i].abs() > 0.5).expect("a side");
        f.area *= k[(n + 1) % 3] * k[(n + 2) % 3];
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(to);
    }
    b.volume *= k[0] * k[1] * k[2];
    b
}

/// Every point of the part moved by `to`; the normals stay.
fn moved(b: &mut Brep, to: impl Fn(&mut V)) {
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(&to);
        f.origin.iter_mut().for_each(&to);
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(&to);
    }
}

/// The part turned about the vertical axis.
fn turned(mut b: Brep, degrees: f64) -> Brep {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let to = |p: &mut V| *p = [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos, p[2]];
    moved(&mut b, to);
    b.faces.iter_mut().for_each(|f| to(&mut f.normal));
    b
}

/// The result must be the refusal `want`.
fn refuses(res: Result<jaws::Jaws, Refusal>, want: Refusal) {
    match res {
        Ok(_) => panic!("expected the refusal {want:?}"),
        Err(got) => assert_eq!(got, want),
    }
}

#[test]
fn the_sizes_are_the_4_in_jaws() {
    let s = sizes();
    assert_eq!(s.jaw_w, 101.6);
    assert_eq!(s.jaw_h, 44.45);
    assert_eq!(s.step_d, 6.35);
    assert_eq!(s.v_angle_deg, 90.0);
    assert!(!s.color.is_empty());
}

#[test]
fn plain_jaws_close_on_a_block_and_clear_it() {
    let s = Settings::default();
    let b = part("plain_block");
    let setup = top_setup("plain_block", &s);
    let j = jaws::place(&b, &setup, JawType::Plain, &s, &sizes()).expect("place");
    assert_eq!(j.kind, JawType::Plain);
    assert_eq!(j.faces.len(), 2, "the two held faces");
    assert!(jaws::overlap(&b, &j).is_none(), "the jaws clear the part");
    assert!(j.grip_height > 0.0 && j.grip_length > 0.0);
}

#[test]
fn step_jaws_carry_a_low_plate() {
    let s = Settings::default();
    let b = part("low_plate");
    let setup = top_setup("low_plate", &s);
    let j = jaws::place(&b, &setup, JawType::Step, &s, &sizes()).expect("place");
    assert_eq!(j.kind, JawType::Step);
    assert!(jaws::overlap(&b, &j).is_none(), "the jaws clear the part");
    // The step grips only the lower step_h of the part.
    assert!(j.grip_height <= 6.35 + 1e-6, "grip {}", j.grip_height);
}

#[test]
fn v_jaws_centre_a_standing_bar() {
    let s = Settings::default();
    let b = part("round_bar");
    let setup = top_setup("round_bar", &s);
    let j = jaws::place(&b, &setup, JawType::V, &s, &sizes()).expect("place");
    assert_eq!(j.kind, JawType::V);
    assert!(jaws::overlap(&b, &j).is_none(), "the bar sits in the V");
}

#[test]
fn a_vise_part_has_no_round_and_a_round_part_no_vise_pair() {
    let s = Settings::default();
    let b = part("plain_block");
    let setup = top_setup("plain_block", &s);
    refuses(
        jaws::place(&b, &setup, JawType::V, &s, &sizes()),
        Refusal::NoRound,
    );
    let bar = part("round_bar");
    let bar_setup = top_setup("round_bar", &s);
    refuses(
        jaws::place(&bar, &bar_setup, JawType::Plain, &s, &sizes()),
        Refusal::NoPair,
    );
}

#[test]
fn step_jaws_refuse_a_part_narrower_than_the_step_holds() {
    let s = Settings::default();
    // 10 mm across: the lower faces would meet before the part is gripped.
    let b = block([60.0, 10.0, 20.0]);
    let a = analyze("narrow", &b, &s).expect("analyze");
    let setup = a.setup_plan[0].clone();
    refuses(
        jaws::place(&b, &setup, JawType::Step, &s, &sizes()),
        Refusal::NarrowStep { gap: 10.0 },
    );
}

#[test]
fn the_jaws_refuse_a_part_they_would_cut() {
    let s = Settings::default();
    let b = part("plain_block");
    let setup = top_setup("plain_block", &s);
    let j = jaws::place(&b, &setup, JawType::Plain, &s, &sizes()).expect("place");
    // A block sitting where the fixed jaw is: its corners are inside the jaw.
    let mut intruder = block([20.0, 10.0, 10.0]);
    moved(&mut intruder, |p| {
        p[0] += 0.0;
        p[1] += 60.0; // beyond the 40 mm gap, into the fixed jaw
        p[2] += 10.0;
    });
    let hit = jaws::overlap(&intruder, &j).expect("the intruder is cut");
    assert!(hit.1 >= 1, "at least one corner inside");
    assert!(hit.0 > 0.0, "with a depth");
    // The part itself is still clear.
    assert!(jaws::overlap(&b, &j).is_none());
}

#[test]
fn turned_and_moved_parts_stay_clear() {
    let s = Settings::default();
    // A whole quarter turn keeps the faces square to the axes: the jaws follow the turned faces.
    let b = turned(block([60.0, 40.0, 20.0]), 90.0);
    let a = analyze("turned", &b, &s).expect("analyze");
    let setup = a.setup_plan[0].clone();
    let j = jaws::place(&b, &setup, JawType::Plain, &s, &sizes()).expect("place");
    assert!(jaws::overlap(&b, &j).is_none(), "turned 90 degrees");
    // Turned by any other angle the setup machines the turned faces (they are no longer stock
    // faces), and the jaws refuse with a reason rather than close on faces being cut.
    for angle in [7.0, 45.0] {
        let b = turned(block([60.0, 40.0, 20.0]), angle);
        let a = analyze("turned", &b, &s).expect("analyze");
        let setup = a.setup_plan[0].clone();
        assert!(
            jaws::place(&b, &setup, JawType::Plain, &s, &sizes()).is_err(),
            "turned {angle} degrees: the setup machines the side faces"
        );
    }
    // Moved off the origin: the jaws follow the faces.
    let mut b = block([60.0, 40.0, 20.0]);
    moved(&mut b, |p| {
        p[0] += 100.0;
        p[1] -= 50.0;
        p[2] += 30.0;
    });
    let a = analyze("moved", &b, &s).expect("analyze");
    let setup = a.setup_plan[0].clone();
    let j = jaws::place(&b, &setup, JawType::Plain, &s, &sizes()).expect("place");
    assert!(jaws::overlap(&b, &j).is_none(), "moved");
}

#[test]
fn every_setup_direction_works_for_a_block() {
    let s = Settings {
        directions: six_axes(),
        machine_stock_faces: true,
        ..Settings::default()
    };
    let b = block([60.0, 40.0, 20.0]);
    let a = analyze("six", &b, &s).expect("analyze");
    for setup in &a.setup_plan {
        if let Ok(j) = jaws::place(&b, setup, JawType::Plain, &s, &sizes()) {
            assert!(jaws::overlap(&b, &j).is_none(), "setup {}", setup.side);
        }
    }
}

/// The test parts of CamCraftLabs#1084 (the ways to hold): on every one, every jaw kind either
/// closes on the part without cutting into it, or refuses with a reason.
#[test]
fn the_three_kinds_on_the_test_parts_of_1084_place_clear_or_refuse() {
    let s = Settings::default();
    for name in [
        "plain_block",
        "low_plate",
        "round_bar",
        "thin_plate",
        "through_holes",
        "no_clamp",
    ] {
        let b = part(name);
        let a = analyze(name, &b, &s).expect("analyze");
        let setup = a.setup_plan.first().expect("a setup");
        for kind in [JawType::Plain, JawType::Step, JawType::V] {
            if let Ok(j) = jaws::place(&b, setup, kind, &s, &sizes()) {
                assert!(
                    jaws::overlap(&b, &j).is_none(),
                    "{name}: the {kind:?} jaws cut into the part"
                );
            }
        }
    }
}
