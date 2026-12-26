//! The soft jaws (CamCraftLabs#1294): two blocks that close on the two opposite sides of the
//! outline of a part with no pair of parallel faces; the shop mills them to the part's own shape,
//! so what **Show jaws** draws are the blocks at the outline's width. The placement refuses with a
//! reason when the sides do not stay, the vise is too small, or the part is too low, and the jaws
//! clear the part as every other kind does.
//!
//! - `no_clamp`, turned over: the part the ways to hold name soft jaws on (#1084); the jaws close
//!   on its sides and touch at least the grip of the settings.
//! - A steep pyramid: its sides lean too far to be sides of the part, so no two opposite sides
//!   stay: the refusal `NoOutline`.
//! - A hex across 150 mm: wider than the vise opens: the refusal `Wide`.
//! - A hex 2 mm tall: the jaws would touch too little of the height: the refusal `LowGrip`.
//! - A tapered plate with a wall along one side: the grip is what both jaws touch, the edge of the
//!   plate, and not the height of the wall.
//! - `sheet_holes_bad`: its two sides share no length along the jaws: the refusal `NoOutline`.

#[path = "common/shapes.rs"]
mod shapes;

use machinability::brep::Brep;
use machinability::geom::{Mesh, V, cross, sub, unit};
use machinability::jaws::{self, JawType, Refusal, Sizes};
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::{Settings, analyze, holdways, reader};
use shapes::{P, Shape, band, down, up, walls};

fn part(name: &str) -> Brep {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    reader::load(&path).expect("load")
}

fn sizes() -> Sizes {
    Sizes::load().expect("the 4 in jaw sizes")
}

/// Every face of the part is cut, the stock faces too: a top and a bottom setup (as in
/// tests/hold_ways.rs), so the bottom setup is the one the ways to hold name soft jaws on.
fn both_sides() -> Settings {
    Settings {
        directions: six_axes(),
        machine_stock_faces: true,
        ..Settings::default()
    }
}

/// A prism over `outline`, standing on z = 0 and `h` tall.
fn prism(outline: &[P], h: f64) -> Brep {
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(outline, 0.0)]);
    s.plane([0.0, 0.0, 1.0], vec![up(outline, h)]);
    walls(&mut s, outline, outline, 0.0, h);
    s.done()
}

/// A regular hexagon across the flats, with a vertex at +X.
fn hex(across: f64, h: f64) -> Brep {
    let r = across / 3.0f64.sqrt();
    let outline: Vec<P> = (0..6)
        .map(|k| {
            let (sin, cos) = (k as f64 * 60.0).to_radians().sin_cos();
            [r * cos, r * sin]
        })
        .collect();
    prism(&outline, h)
}

fn setup(direction: V) -> Setup {
    Setup {
        side: "here".into(),
        direction,
        faces: vec![],
        hold: Hold::None,
    }
}

#[test]
fn the_soft_way_is_a_jaw_kind() {
    assert_eq!(JawType::of_way("soft_jaws"), Some(JawType::Soft));
    assert_eq!(JawType::of_way("vise"), Some(JawType::Plain));
    assert_eq!(JawType::of_way("toe_clamps"), None);
}

#[test]
fn the_soft_jaws_close_on_the_sides_that_stay() {
    let s = both_sides();
    let b = part("no_clamp");
    let a = analyze("no_clamp", &b, &s).expect("analyze");
    // The ways to hold name soft jaws on the bottom setup (tests/hold_ways.rs holds this).
    let ways = holdways::advices(&b, &Mesh::from_brep(&b), &a.setup_plan, &s).expect("advices");
    let last = ways.len() - 1;
    assert!(
        ways[last].iter().any(|w| w.id == "soft_jaws"),
        "{:?}",
        ways[last]
    );
    let setup = a.setup_plan[last].clone();
    let j = jaws::place(
        &b,
        (&setup, &a.setup_plan[last + 1..]),
        JawType::Soft,
        &s,
        &sizes(),
    )
    .expect("the soft jaws fit");
    assert_eq!(j.kind, JawType::Soft);
    assert!(j.grip_height >= s.min_grip, "{}", j.grip_height);
    assert_eq!(j.faces, [1, 5], "the faces the jaws press on");
    // Both jaws touch all 30 mm of the height, and share 56.16 mm of the length.
    assert!((j.grip_height - 30.0).abs() < 1e-3, "{}", j.grip_height);
    assert!((j.grip_length - 56.16).abs() < 1e-2, "{}", j.grip_length);
    assert!(jaws::overlap(&b, &j).is_none(), "the jaws clear the part");
}

/// A pyramid with a square base of `base` and its apex `h` above: its sides lean more than 30
/// degrees from the tool, so they are no sides of the part.
fn pyramid(base: f64, h: f64) -> Brep {
    let x = base / 2.0;
    let outline = vec![[-x, -x], [x, -x], [x, x], [-x, x]];
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&outline, 0.0)]);
    let apex = [0.0, 0.0, h];
    for i in 0..4 {
        let a = [outline[i][0], outline[i][1], 0.0];
        let b = [outline[(i + 1) % 4][0], outline[(i + 1) % 4][1], 0.0];
        let n = unit(cross(sub(b, a), sub(apex, a)));
        s.plane(n, vec![vec![a, b, apex]]);
    }
    s.done()
}

#[test]
fn the_soft_jaws_refuse_when_no_side_stays() {
    let s = Settings::default();
    // A steep pyramid has no side of the part: no two opposite sides for the jaws to close on.
    let b = pyramid(30.0, 20.0);
    match jaws::place(
        &b,
        (&setup([0.0, 0.0, 1.0]), &[]),
        JawType::Soft,
        &s,
        &sizes(),
    ) {
        Ok(_) => panic!("a steep pyramid has no sides for the soft jaws"),
        Err(Refusal::NoOutline) => {}
        Err(e) => panic!("a steep pyramid: {e:?}"),
    }
}

#[test]
fn the_soft_jaws_refuse_when_they_would_open_far() {
    let s = Settings::default();
    // Across the flats 150 mm, and the vise of the settings opens 101.6 mm.
    let b = hex(150.0, 20.0);
    match jaws::place(
        &b,
        (&setup([0.0, 0.0, 1.0]), &[]),
        JawType::Soft,
        &s,
        &sizes(),
    ) {
        Ok(_) => panic!("a hex of 150 mm is wider than the vise"),
        Err(Refusal::Wide { gap, vise }) => {
            assert!((gap - 150.0).abs() < 1e-6, "{gap}");
            assert!((vise - s.vise_width).abs() < 1e-9, "{vise}");
        }
        Err(e) => panic!("a wide hex: {e:?}"),
    }
}

#[test]
fn the_soft_jaws_refuse_when_the_part_is_low() {
    let s = Settings::default();
    // A hex 2 mm tall: the jaws would touch only 2 mm of its height.
    let b = hex(40.0, 2.0);
    match jaws::place(
        &b,
        (&setup([0.0, 0.0, 1.0]), &[]),
        JawType::Soft,
        &s,
        &sizes(),
    ) {
        Ok(j) => panic!("a grip of {} mm on a hex 2 mm tall", j.grip_height),
        Err(Refusal::LowGrip { grip, min }) => {
            assert!((grip - 2.0).abs() < 1e-6, "{grip}");
            assert!((min - s.min_grip).abs() < 1e-9, "{min}");
        }
        Err(e) => panic!("a low hex: {e:?}"),
    }
}

/// A plate 150 mm long and `h` thick, 60 wide at one end and 40 at the other, with a wall 8 wide
/// along its straight side, up to 20 above the bottom.
fn bracket(h: f64) -> Brep {
    let (o, w) = ([[0.0, 0.0], [150.0, 0.0], [150.0, 40.0], [0.0, 60.0]], 8.0);
    let (i, k) = ([150.0, w], [0.0, w]);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&o, 0.0)]);
    s.plane([0.0, 0.0, 1.0], vec![up(&[k, i, o[2], o[3]], h)]);
    s.plane([0.0, 0.0, 1.0], vec![up(&[o[0], o[1], i, k], 20.0)]);
    let wall = |a: P, b: P, z0: f64, z1: f64| band(&[a, b], &[a, b], z0, z1);
    s.plane([0.0, -1.0, 0.0], wall(o[0], o[1], 0.0, 20.0));
    s.plane([0.0, 1.0, 0.0], wall(i, k, h, 20.0));
    s.plane(unit([20.0, 150.0, 0.0]), wall(o[2], o[3], 0.0, h));
    let right = [wall(o[1], i, 0.0, 20.0), wall(i, o[2], 0.0, h)].concat();
    s.plane([1.0, 0.0, 0.0], right);
    let left = [wall(o[3], k, 0.0, h), wall(k, o[0], 0.0, 20.0)].concat();
    s.plane([-1.0, 0.0, 0.0], left);
    s.done()
}

#[test]
fn the_grip_is_what_both_jaws_touch() {
    let s = Settings::default();
    // The ends of the bracket are cut, so the jaws close on its two long sides.
    let ends = Setup {
        faces: vec![6, 7],
        ..setup([0.0, 0.0, -1.0])
    };
    let place = |h: f64| jaws::place(&bracket(h), (&ends, &[]), JawType::Soft, &s, &sizes());
    let j = place(6.0).expect("a plate 6 thick");
    assert!((j.grip_height - 6.0).abs() < 1e-6, "{}", j.grip_height);
    // The straight side and the edge of the plate, not the inner face of the wall.
    assert_eq!(j.faces, [3, 5]);
    for h in [1.0, 2.0] {
        match place(h) {
            Ok(j) => panic!("a grip of {} mm on a plate {h} thick", j.grip_height),
            Err(Refusal::LowGrip { grip, .. }) => assert!((grip - h).abs() < 1e-6, "{grip}"),
            Err(e) => panic!("a plate {h} thick: {e:?}"),
        }
    }
}

#[test]
fn the_soft_jaws_refuse_sides_that_share_no_length() {
    let s = Settings::default();
    let b = part("sheet_holes_bad");
    let a = analyze("sheet_holes_bad", &b, &s).expect("analyze");
    let (p, later) = a.setup_plan.split_first().expect("a setup");
    // One jaw would touch 0 to 40 mm along the jaws, the other -3 to -1.5 mm.
    match jaws::place(&b, (p, later), JawType::Soft, &s, &sizes()) {
        Ok(j) => panic!("jaws that turn the part: {:?}, {}", j.faces, j.grip_length),
        Err(e) => assert_eq!(e, Refusal::NoOutline),
    }
}
