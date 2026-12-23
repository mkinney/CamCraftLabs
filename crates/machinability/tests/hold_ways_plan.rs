//! The line of the plan and the ways to hold under it say the same thing (CamCraftLabs#1084): the
//! same vise pair, no vise that does not open far enough, no jaws on a face that the setup cuts;
//! and the thickness of a part does not depend on how it lies in the file.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup, setup_text};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, holdways, reader};

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn along_x() -> Settings {
    Settings {
        directions: vec![[1.0, 0.0, 0.0]],
        ..Settings::default()
    }
}

fn ids(a: &Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

/// The part turned about the X axis.
fn tilted(mut b: Brep, degrees: f64) -> Brep {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let to = |p: &mut V| *p = [p[0], p[1] * cos - p[2] * sin, p[1] * sin + p[2] * cos];
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(to);
        f.origin.iter_mut().for_each(to);
        f.axis.iter_mut().for_each(to);
        to(&mut f.normal);
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(to);
    }
    b
}

#[test]
fn the_round_face_of_round_stock_is_held_only_when_the_setup_does_not_cut_it() {
    let b = part("round_bar");
    // Along its axis it is the surface of the stock, as the flat sides of a block are: not cut.
    let a = analyze("bar", &b, &Settings::default()).expect("analyze");
    assert!(a.setup_plan[0].faces.is_empty(), "{:?}", a.setup_plan);
    assert!(ids(&a, 0).contains(&"v_jaw"), "{:?}", ids(&a, 0));
    // From the side alone the score counts it as cut, and so does the plan.
    let a = analyze("bar", &b, &along_x()).expect("analyze");
    assert_eq!(a.setup_plan[0].faces, [0]);
    assert!(!ids(&a, 0).contains(&"v_jaw"), "{:?}", ids(&a, 0));
    // A setup that does cut it cannot be held by it, whatever the settings say.
    for machine_stock_faces in [false, true] {
        let s = Settings {
            machine_stock_faces,
            ..along_x()
        };
        let plan = [Setup {
            side: "right".into(),
            direction: [1.0, 0.0, 0.0],
            faces: vec![0],
            hold: Hold::None,
        }];
        let ways = holdways::advices(&b, &Mesh::from_brep(&b), &plan, &s).expect("advices");
        assert!(
            ways[0]
                .iter()
                .all(|w| w.id != "v_jaw" && w.id != "chuck_collet"),
            "{ways:?}"
        );
    }
    let s = Settings {
        machine_stock_faces: true,
        ..along_x()
    };
    let a = analyze("bar", &b, &s).expect("analyze");
    assert!(a.setup_plan[0].faces.contains(&0));
    assert!(!ids(&a, 0).contains(&"v_jaw"), "{:?}", ids(&a, 0));
}

#[test]
fn the_plan_names_the_pair_of_the_advice_and_no_vise_that_is_too_small() {
    let b = part("low_plate");
    let run = |vise_width: f64| {
        let s = Settings {
            vise_width,
            ..Settings::default()
        };
        analyze("plate", &b, &s).expect("analyze")
    };
    let wide = run(101.6);
    assert_eq!(wide.setup_plan[0].hold, Hold::Vise { faces: [2, 3] });
    assert!(wide.hold_ways[0][0].reason.contains("(2 and 3) 50.0 mm"));
    let small = run(40.0);
    let line = setup_text(&small.setup_plan[0]);
    assert!(
        line.ends_with("needs a vise that opens to 50.0 mm, for faces 2 and 3"),
        "{line}"
    );
    assert!(!small.setup_plan_text.contains("held in a vise"));
    assert_eq!(ids(&small, 0), ["plate_clamps"]);
    // The vise of the shop is no property of the design: the rating stays.
    assert_eq!(wide.score, small.score);
    assert_eq!(wide.verdict, small.verdict);
    assert_eq!(wide.report.findings.len(), small.report.findings.len());
}

#[test]
fn the_plan_and_the_advice_agree_on_the_vise_for_the_stored_parts() {
    let names = [
        "machinability_demo",
        "clean",
        "three_setups",
        "loft_overhang",
        "through_holes",
        "round_bar",
        "thin_plate",
        "no_clamp",
    ];
    for name in names {
        for vise_width in [25.0, 60.0, 101.6] {
            let s = Settings {
                vise_width,
                directions: six_axes(),
                ..Settings::default()
            };
            let a = analyze(name, &part(name), &s).expect("analyze");
            for (i, p) in a.setup_plan.iter().enumerate() {
                let ways = ids(&a, i);
                let vise = matches!(p.hold, Hold::Vise { .. });
                assert_eq!(
                    vise,
                    ways.contains(&"vise"),
                    "{name} {} at {vise_width}: {:?} {ways:?}",
                    p.side,
                    p.hold
                );
            }
        }
    }
}

#[test]
fn the_thickness_of_a_plate_does_not_depend_on_how_it_lies_in_the_file() {
    for angle in [0.0, 1.0, 17.0, 45.0, 90.0] {
        let a = analyze("plate", &tilted(part("thin_plate"), angle), &along_x()).expect("analyze");
        let way = a.hold_ways[0].iter().find(|w| w.id == "tabs_frame");
        let way = way.unwrap_or_else(|| panic!("at {angle}: {:?}", ids(&a, 0)));
        assert!(
            way.reason.contains("2.0 mm at its thinnest"),
            "at {angle}: {}",
            way.reason
        );
    }
    // A pin 2 mm across is 2 mm thick, although its flat ends are 60 mm apart.
    let mut pin = part("round_bar");
    let thin = |p: &mut V| *p = [p[0] / 15.0, p[1] / 15.0, p[2]];
    for f in &mut pin.faces {
        f.vertices.iter_mut().for_each(thin);
        f.origin.iter_mut().for_each(thin);
        f.radius = f.radius.map(|r| r / 15.0);
        f.area /= if f.kind == "plane" { 225.0 } else { 15.0 };
    }
    for angle in [0.0, 30.0] {
        let t = machinability::sizes::thickness(&tilted(pin.clone(), angle), [1.0, 0.0, 0.0]);
        assert!((t - 2.0).abs() < 0.03, "{t} at {angle}");
    }
}
