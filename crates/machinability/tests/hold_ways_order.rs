//! The order of the setups (CamCraftLabs#1084): a side that a later setup of the plan still cuts is
//! not there yet, so no setup before it is told to grip that side.

mod common;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::Hold;
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, access, analyze, holdways, plan, reader};

const TURNED_OVER: [V; 2] = [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];

fn from(b: &Brep, directions: &[V]) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

fn ids(a: &Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

/// The stored parts of the machinability and the mold tests.
fn stored() -> Vec<(String, Brep)> {
    let mut paths: Vec<_> = ["parts", "../mold/test-parts", "../mold/parts"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(data(dir)).expect("the parts"))
        .map(|e| e.expect("entry").path())
        .filter(|p| p.to_string_lossy().ends_with(".brep.json"))
        .collect();
    paths.sort();
    assert!(paths.len() > 100, "{}", paths.len());
    let load = |p: &std::path::PathBuf| {
        let p = p.to_string_lossy().to_string();
        (p.clone(), reader::load(&p).expect("load"))
    };
    paths.iter().map(load).collect()
}

/// The clip of these parts is cut from the right and from the left: the right setup, the first,
/// does not grip the face that the left one makes. Nor does it close on the tip of the clip (faces 3
/// and 13, 10 x 3.5 mm, as expected here at first): the sides of the plate, 14 and 15, share 40 x 4.
/// The plate of `snap_root_thick` is 2.5 mm thin, too low for the jaws: there the stock holds it.
#[test]
fn the_first_setup_does_not_grip_what_the_second_one_cuts() {
    let sides = &six_axes()[2..];
    for name in [
        "snap_root_ok",
        "snap_root_sink",
        "snap_root_thick",
        "snap_root_tight",
    ] {
        let path = data(&format!("../mold/test-parts/{name}.brep.json"));
        let a = from(&reader::load(&path).expect("load"), sides);
        assert!(a.setup_plan[1].faces.contains(&11), "{name}");
        if name == "snap_root_thick" {
            assert_eq!(a.setup_plan[0].hold, Hold::Stock, "{name}");
            assert_eq!(ids(&a, 0), ["raw_stock"], "{name}");
            continue;
        }
        let sides = Hold::Vise { faces: [14, 15] };
        assert_eq!(a.setup_plan[0].hold, sides, "{name}");
        let why = &a.hold_ways[0][0].reason;
        assert!(why.contains("(14 and 15)"), "{name}: {why}");
    }
}

/// The rib under the plate is cut by the second setup; the first one grips the sides of the stock.
#[test]
fn a_ribbed_plate_is_gripped_by_its_stock_sides_first() {
    let a = from(&shapes::ribbed(), &TURNED_OVER);
    assert_eq!(a.setup_plan.len(), 2, "{}", a.setup_plan_text);
    let why = &a.hold_ways[0][0].reason;
    assert!(why.contains("60.0 mm apart"), "{why}");
    assert!(a.setup_plan_text.contains("held in a vise"));
}

/// The drafted sides of the tray are cut by the second setup: the first one has square stock, and
/// no soft jaws cut to a side that is not there. The second has nothing but the stock left on.
#[test]
fn a_drafted_tray_is_gripped_by_its_raw_stock_first() {
    for lean in [1.0, 2.0, 4.0] {
        let a = from(&shapes::tray(lean), &TURNED_OVER);
        assert_eq!(a.setup_plan.len(), 2, "{}", a.setup_plan_text);
        assert_eq!(ids(&a, 0), ["raw_stock"], "{lean}");
        assert_eq!(ids(&a, 1), ["stock_left"], "{lean}");
    }
}

/// When a later setup cuts the only pair, the line of the plan says that the stock holds the part.
#[test]
fn the_plan_says_when_only_the_stock_holds_a_setup() {
    let b = shapes::block(60.0, 40.0, 20.0, 8.0);
    let mesh = Mesh::from_brep(&b);
    let up = [0.0, 0.0, 1.0];
    // The sides are the faces 1 to 4; the pocket is cut first, the sides after it.
    let first = plan::hold_before(&b, &mesh, up, (&[], &[1, 2, 3, 4]), 3.0, 101.6);
    assert_eq!(first, Hold::Stock);
    assert!(plan::hold_text(&first).contains("held by the stock"));
    // One pair is left alone: the jaws close on it, although it is the wider one.
    let first = plan::hold_before(&b, &mesh, up, (&[], &[1, 3]), 3.0, 101.6);
    assert_eq!(first, Hold::Vise { faces: [2, 4] });
}

/// On every stored part, from all six sides, the four sides, and each two opposite ones: neither
/// the line of the plan nor the advice names a face that this setup or a later one cuts, and a
/// part that can be held is never said to have no hold because of a later setup.
#[test]
fn no_setup_of_a_stored_part_grips_a_face_that_is_still_to_be_cut() {
    let sets: [&[usize]; 6] = [
        &[0, 1, 2, 3, 4, 5],
        &[5, 4, 3, 2, 1, 0],
        &[2, 3, 4, 5],
        &[0, 1],
        &[2, 3],
        &[5, 4],
    ];
    let parts = stored();
    let check = |(name, b): &(String, Brep)| {
        let mesh = Mesh::from_brep(b);
        for machine_stock_faces in [false, true] {
            let s = Settings {
                directions: six_axes(),
                machine_stock_faces,
                ..Settings::default()
            };
            let acc = access::compute(b, &mesh, &s);
            for set in sets {
                let setups = plan::plan(b, &mesh, &acc, set, &s);
                let all = holdways::advices(b, &mesh, &setups, &s).expect("advices");
                for (i, (p, ways)) in setups.iter().zip(&all).enumerate() {
                    let what = format!("{name} {} of {set:?}: {:?} {ways:?}", p.side, p.hold);
                    let taken = |f: usize| setups[i..].iter().any(|p| p.faces.contains(&f));
                    if let Hold::Vise { faces } | Hold::WideVise { faces, .. } = p.hold {
                        assert!(!faces.iter().any(|f| taken(*f)), "{what}");
                    }
                    let vise = matches!(p.hold, Hold::Vise { .. });
                    assert_eq!(vise, ways.iter().any(|w| w.id == "vise"), "{what}");
                    if p.hold == Hold::Stock {
                        let jaws = ["step_jaws", "stock_left"];
                        assert!(!ways.iter().any(|w| jaws.contains(&&*w.id)), "{what}");
                    }
                    let alone =
                        plan::hold(b, &mesh, p.direction, &p.faces, s.min_grip, s.vise_width);
                    assert!(p.hold != Hold::None || alone == Hold::None, "{what}");
                }
            }
        }
    };
    std::thread::scope(|scope| {
        for part in parts.chunks(parts.len().div_ceil(6)) {
            scope.spawn(move || part.iter().for_each(check));
        }
    });
}
