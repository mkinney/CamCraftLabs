//! Two more contradictions between a setup and its ways to hold (CamCraftLabs#1084): screws through
//! holes that are still to be cut, and a face to sit on that is wide enough only because of how the
//! part lies in the file.

mod common;

use common::{data, transform};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, cross, dot, unit};
use machinability::plan::{Hold, Setup, hold};
use machinability::settings::six_axes;
use machinability::{Settings, access, analyze, holdways, plan, reader};

const UP: V = [0.0, 0.0, 1.0];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn stored() -> Vec<(String, Brep)> {
    let mut names: Vec<String> = std::fs::read_dir(data("parts"))
        .expect("the parts")
        .filter_map(|e| e.expect("entry").file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".brep.json").map(str::to_string))
        .collect();
    names.sort();
    assert!(names.len() > 20, "{names:?}");
    names.into_iter().map(|n| (n.clone(), part(&n))).collect()
}

fn setup(side: &str, z: f64, faces: &[usize]) -> Setup {
    Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::None,
    }
}

fn ids(b: &Brep, plan: &[Setup]) -> Vec<Vec<String>> {
    holdways::advices(b, &Mesh::from_brep(b), plan, &Settings::default())
        .expect("advices")
        .iter()
        .map(|w| w.iter().map(|w| w.id.clone()).collect())
        .collect()
}

/// A turn about the unit vector `a` (Rodrigues' formula).
fn turn(a: V, degrees: f64) -> impl Fn(V) -> V + Copy {
    let (sin, cos) = degrees.to_radians().sin_cos();
    move |p: V| {
        let (k, x) = (dot(a, p) * (1.0 - cos), cross(a, p));
        [0, 1, 2].map(|i| p[i] * cos + x[i] * sin + a[i] * k)
    }
}

/// `plain_block` with its box stretched to `size`; the areas are set to match.
fn block(size: V) -> Brep {
    let k = [size[0] / 60.0, size[1] / 40.0, size[2] / 20.0];
    let normals: Vec<V> = part("plain_block").faces.iter().map(|f| f.normal).collect();
    let mut b = transform(
        &part("plain_block"),
        |p| [0, 1, 2].map(|i| p[i] * k[i]),
        false,
    );
    for (f, n) in b.faces.iter_mut().zip(normals) {
        f.normal = n;
        let i = (0..3).find(|&i| n[i].abs() > 0.5).expect("a side");
        f.area *= k[(i + 1) % 3] * k[(i + 2) % 3];
    }
    b.volume *= k[0] * k[1] * k[2];
    b
}

/// The holes (faces 6 to 9) are there for the screws only when nothing is left to cut in them.
#[test]
fn screws_go_only_through_holes_that_are_finished() {
    let b = part("through_holes");
    let holes = [6, 7, 8, 9];
    let has = |plan: &[Setup]| ids(&b, plan)[1].contains(&"own_holes".to_string());
    // The second setup cuts one side and leaves the holes and the face round them.
    assert!(has(&[
        setup("top", 1.0, &holes),
        setup("bottom", -1.0, &[1])
    ]));
    // It cuts the second half of all the holes: the screws would stand in the tool's way.
    let shared = setup("bottom", -1.0, &[1, 6, 7, 8, 9]);
    assert!(!has(&[setup("top", 1.0, &holes), shared]));
    // It cuts three of them: one screw is left, and the part turns about it.
    let three = setup("bottom", -1.0, &[1, 6, 7, 8]);
    assert!(!has(&[setup("top", 1.0, &holes), three]));
    // It cuts two of them: the other two hold the part.
    let two = setup("bottom", -1.0, &[1, 6, 7]);
    assert!(has(&[setup("top", 1.0, &holes), two]));
    // A later setup finishes them: they do not go through yet.
    let plan = [
        setup("top", 1.0, &holes),
        setup("bottom", -1.0, &[1]),
        setup("top", 1.0, &holes),
    ];
    assert!(!has(&plan));
}

/// On every stored part, from all six sides in one plan and from each two opposite sides, the
/// screws go only through holes that the setup and the ones after it leave.
#[test]
fn no_stored_part_is_held_by_holes_that_are_still_to_be_cut() {
    for (name, b) in &stored() {
        let mesh = Mesh::from_brep(b);
        for machine_stock_faces in [false, true] {
            let s = Settings {
                directions: six_axes(),
                machine_stock_faces,
                ..Settings::default()
            };
            let acc = access::compute(b, &mesh, &s);
            let orders = [[0, 1, 2, 3, 4, 5], [5, 4, 3, 2, 1, 0]];
            let pairs = [[0, 1], [1, 0], [2, 3], [3, 2], [4, 5], [5, 4]];
            let sets = orders.iter().map(|o| &o[..]);
            for set in sets.chain(pairs.iter().map(|p| &p[..])) {
                let setups = plan::plan(b, &mesh, &acc, set, &s);
                let all = holdways::advices(b, &mesh, &setups, &s).expect("advices");
                for (i, ways) in all.iter().enumerate() {
                    if ways.iter().all(|w| w.id != "own_holes") {
                        continue;
                    }
                    let d = setups[i].direction;
                    let free = machinability::cyl::groups(b)
                        .iter()
                        .filter(|g| g.is_hole() && dot(unit(g.axis), d).abs() > 0.99)
                        .filter(|g| {
                            let left = |p: &Setup| g.faces.iter().all(|f| !p.faces.contains(f));
                            setups[i..].iter().all(left)
                        })
                        .count();
                    assert!(free >= 2, "{name} {} of {set:?}: {ways:?}", setups[i].side);
                }
            }
        }
    }
}

/// A 2 mm wide strip has no face to sit on for 3 mm of grip, however it is turned: 2 mm of width
/// reads as 14 mm along the file's axes at 45 degrees.
#[test]
fn the_width_of_the_seat_does_not_depend_on_how_the_part_lies_in_the_file() {
    let strip = block([20.0, 2.0, 2.0]);
    let sheet = block([20.0, 4.0, 2.0]);
    for degrees in [0.0, 2.0, 20.0, 45.0, 70.0, 90.0] {
        let b = transform(&strip, turn(UP, degrees), false);
        let cut = [0, 1, 2, 3];
        let ways = &ids(&b, &[setup("top", 1.0, &cut)])[0];
        for way in [
            "tape_glue_vacuum",
            "toe_clamps",
            "plate_clamps",
            "own_holes",
        ] {
            assert!(!ways.contains(&way.to_string()), "at {degrees}: {ways:?}");
        }
        // The line of the plan and MACH-HOLD say the same as the advice.
        assert_eq!(
            hold(&b, &Mesh::from_brep(&b), UP, &cut, 3.0, 101.6),
            Hold::None,
            "at {degrees}"
        );
        let a = analyze("strip", &b, &Settings::default()).expect("analyze");
        assert_eq!(a.setup_plan[0].hold, Hold::None, "at {degrees}");
        let found = a.report.findings.iter().any(|f| f.rule_id == "MACH-HOLD");
        assert!(found, "at {degrees}");
        // A sheet 4 mm wide is wide enough at each angle.
        let b = transform(&sheet, turn(UP, degrees), false);
        let ways = &ids(&b, &[setup("top", 1.0, &cut)])[0];
        assert_eq!(ways[0], "tape_glue_vacuum", "at {degrees}");
        let on = hold(&b, &Mesh::from_brep(&b), UP, &cut, 3.0, 101.6);
        assert!(matches!(on, Hold::Seat { .. }), "at {degrees}: {on:?}");
    }
}

/// The left side of `compound_angle` is a face to sit on, straight or turned. Read along the file's
/// axes it was one only when the part lay straight, and MACH-HOLD spoke for the turned part alone.
#[test]
fn a_turned_part_gets_no_hold_finding_that_the_straight_one_does_not_get() {
    let left: V = [-1.0, 0.0, 0.0];
    let s = Settings {
        directions: vec![left],
        ..Settings::default()
    };
    for degrees in [0.0, 20.0, 45.0] {
        let b = transform(&part("compound_angle"), turn(left, degrees), false);
        let a = analyze("compound_angle", &b, &s).expect("analyze");
        let mut found = a.report.findings.iter().map(|f| &f.rule_id);
        assert!(found.all(|id| id != "MACH-HOLD"), "at {degrees}");
    }
}

/// The hold of the plan's line turns with the part, on every stored part from each side.
#[test]
fn the_line_of_the_plan_does_not_depend_on_how_a_part_lies_in_the_file() {
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    let oblique = unit([1.0, 2.0, 3.0]);
    for (name, b) in &stored() {
        let mesh = Mesh::from_brep(b);
        let acc = access::compute(b, &mesh, &six);
        for machine_stock_faces in [false, true] {
            let s = Settings {
                machine_stock_faces,
                ..six.clone()
            };
            for k in 0..6 {
                let p = &plan::plan(b, &mesh, &acc, &[k], &s)[0];
                for (axis, degrees) in [(p.direction, 7.0), (p.direction, 45.0), (oblique, 33.0)] {
                    let to = turn(axis, degrees);
                    let b = transform(b, to, false);
                    let now = hold(
                        &b,
                        &Mesh::from_brep(&b),
                        to(p.direction),
                        &p.faces,
                        s.min_grip,
                        s.vise_width,
                    );
                    let same = match (&now, &p.hold) {
                        (Hold::WideVise { faces: a, .. }, Hold::WideVise { faces: b, .. }) => {
                            a == b
                        }
                        (Hold::WideStock { gap: x }, Hold::WideStock { gap: y }) => {
                            (x - y).abs() < 1e-6
                        }
                        (a, b) => a == b,
                    };
                    assert!(
                        same,
                        "{name} {} by {degrees}: {now:?} is not {:?}",
                        p.side, p.hold
                    );
                }
            }
        }
    }
}

/// When the plan's line says that the part sits on a face, the advice for a thin part uses it.
#[test]
fn the_advice_and_the_line_of_the_plan_name_the_same_seat() {
    for (name, b) in &stored() {
        let mesh = Mesh::from_brep(b);
        for machine_stock_faces in [false, true] {
            let s = Settings {
                directions: six_axes(),
                machine_stock_faces,
                ..Settings::default()
            };
            let acc = access::compute(b, &mesh, &s);
            for k in 0..6 {
                let setups = plan::plan(b, &mesh, &acc, &[k], &s);
                let ways = holdways::advices(b, &mesh, &setups, &s).expect("advices");
                let d = setups[0].direction;
                let thin = machinability::sizes::extent(b, d) < s.min_grip - 1e-6;
                let tape = ways[0].iter().find(|w| w.id == "tape_glue_vacuum");
                match (&setups[0].hold, tape) {
                    (Hold::Seat { face }, Some(w)) => {
                        assert!(
                            w.reason.contains(&format!("(face {face})")),
                            "{name}: {w:?}"
                        );
                    }
                    (Hold::Seat { .. }, None) => assert!(!thin, "{name} {}", setups[0].side),
                    (Hold::None, Some(w)) => panic!("{name} {}: {w:?}", setups[0].side),
                    _ => {}
                }
            }
        }
    }
}
