//! The hints for the work in a setup (CamCraftLabs#1290): each one speaks on a part where it helps
//! and is silent on a common one, and none is a finding or costs points.
//! Provenance: our own tests and our own test parts.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{at, joined};
use common::data;
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, hints, holdways, reader};
use shapes::block;

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn rated(b: &Brep) -> Analysis {
    analyze("part", b, &Settings::default()).expect("analyze")
}

/// The ids of the hints of the setup `side`.
fn of(a: &Analysis, side: &str) -> Vec<String> {
    assert_eq!(a.setup_plan.len(), a.setup_hints.len());
    let i = a.setup_plan.iter().position(|p| p.side == side);
    let i = i.unwrap_or_else(|| panic!("no setup {side}"));
    a.setup_hints[i].iter().map(|h| h.id.clone()).collect()
}

fn text(a: &Analysis, id: &str) -> String {
    let mut all = a.setup_hints.iter().flatten();
    let hint = all.find(|h| h.id == id).expect("the hint");
    hint.text.clone()
}

fn setup(side: &str, z: f64, faces: &[usize]) -> Setup {
    Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::Seat { face: 0 },
    }
}

/// The ids of the hints of each setup of `plan`.
fn planned(b: &Brep, plan: &[Setup], s: &Settings) -> Vec<Vec<String>> {
    let mesh = Mesh::from_brep(b);
    let ways = holdways::advices(b, &mesh, plan, s).expect("advices");
    let hints = hints::hints(b, &mesh, plan, &ways, s);
    let ids = |h: &Vec<hints::Hint>| h.iter().map(|h| h.id.clone()).collect();
    hints.iter().map(ids).collect()
}

fn has(ids: &[String], id: &str) -> bool {
    ids.iter().any(|i| i == id)
}

#[test]
fn common_parts_have_no_hints() {
    for name in ["plain_block", "clean", "thin_wall", "round_bar"] {
        let a = rated(&part(name));
        assert!(a.setup_hints.iter().all(Vec::is_empty), "{name}");
    }
}

#[test]
fn a_thin_plate_shows_the_area_for_the_tape_and_how_side_clamps_push() {
    let a = rated(&part("thin_plate"));
    assert_eq!(of(&a, "top"), ["tape", "side_clamps"]);
    // The plate is 80 x 50 mm: 40 cm² under it.
    let tape = text(&a, "tape");
    assert!(tape.contains("gives 40.0 cm² for the tape"), "{tape}");
}

#[test]
fn a_low_part_can_start_from_thicker_stock_in_its_first_setup_only() {
    let b = part("low_plate");
    assert_eq!(of(&rated(&b), "top"), ["thick_stock"]);
    let plan = [setup("top", 1.0, &[]), setup("bottom", -1.0, &[])];
    let all = planned(&b, &plan, &Settings::default());
    assert!(has(&all[0], "thick_stock"), "{all:?}");
    assert!(!has(&all[1], "thick_stock"), "{all:?}");
}

#[test]
fn the_place_in_the_jaws_depends_on_the_length_of_the_part() {
    // The jaws are 101.6 mm wide.
    for (long, want) in [
        (40.0, Some("middle")),
        (80.0, None),
        (101.6, None),
        (150.0, Some("jack")),
    ] {
        let a = rated(&block(long, 30.0, 25.0, 0.0));
        let ids = of(&a, "top");
        assert_eq!(ids.first().map(String::as_str), want, "{long}: {ids:?}");
        assert!(ids.len() < 2, "{long}: {ids:?}");
    }
}

#[test]
fn a_plate_for_the_parts_own_holes_can_sit_in_the_vise_when_the_part_is_small() {
    let b = part("through_holes");
    let plan = [
        setup("top", 1.0, &[6, 7, 8, 9]),
        setup("bottom", -1.0, &[1]),
    ];
    let all = planned(&b, &plan, &Settings::default());
    assert!(!has(&all[0], "small_plate"), "{all:?}");
    assert!(has(&all[1], "small_plate"), "{all:?}");
    // The part is 60 x 40 mm: too wide for a plate in a vise of 30 mm.
    let narrow = Settings {
        vise_width: 30.0,
        ..Settings::default()
    };
    let all = planned(&b, &plan, &narrow);
    assert!(!has(&all[1], "small_plate"), "{all:?}");
}

/// A square tube 40 x 40, 30 high, with walls of 3 mm.
fn tube() -> Brep {
    let end = |x: f64| at((3.0, 40.0, 30.0), (x, 0.0, 0.0));
    let side = |y: f64| at((34.0, 3.0, 30.0), (0.0, y, 0.0));
    joined(&[end(-18.5), end(18.5), side(-18.5), side(18.5)])
}

#[test]
fn jaws_can_crush_a_part_that_an_earlier_setup_made_hollow() {
    let b = tube();
    let inside: Vec<usize> = (0..b.faces.len())
        .filter(|&f| {
            let (n, v) = (b.faces[f].normal, b.faces[f].vertices[0]);
            n[2].abs() < 0.5 && n[0] * v[0] + n[1] * v[1] < 0.0
        })
        .collect();
    assert_eq!(inside.len(), 4);
    let plan = [setup("top", 1.0, &inside), setup("bottom", -1.0, &[])];
    let all = planned(&b, &plan, &Settings::default());
    // The first setup makes the hollow: its material still stands between the jaws.
    assert!(!has(&all[0], "hollow"), "{all:?}");
    assert_eq!(
        all[1].first().map(String::as_str),
        Some("hollow"),
        "{all:?}"
    );
    // A solid block of the same size is never crushed.
    let solid = block(40.0, 40.0, 30.0, 0.0);
    let plan = [setup("top", 1.0, &[]), setup("bottom", -1.0, &[])];
    let all = planned(&solid, &plan, &Settings::default());
    assert!(!has(&all.concat(), "hollow"), "{all:?}");
}

#[test]
fn hints_are_no_findings() {
    let s = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    let a = analyze("plate", &part("low_plate"), &s).expect("analyze");
    assert!(!a.setup_hints.iter().all(Vec::is_empty));
    assert!(a.report.findings.is_empty());
    assert!((a.score - 100.0).abs() < 1e-9, "{}", a.score);
}

#[test]
fn the_reports_show_the_hints_under_the_ways_to_hold() {
    let b = part("thin_plate");
    let a = rated(&b);
    let page = machinability::page::html(&b, &a);
    assert!(page.contains("Good to know: Face"), "{page}");
    assert!(page.contains(&text(&a, "side_clamps")), "{page}");
    // Two hints: nothing is left to open.
    assert!(!page.contains("More hints:"));
}
