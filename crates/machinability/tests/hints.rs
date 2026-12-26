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

/// A plate 60 x 40 on a foot 40 x 20, 6 high in all (CamCraftLabs#1290, the review of #1298).
fn plate_on_a_foot() -> Brep {
    let foot = at((40.0, 20.0, 3.0), (0.0, 0.0, 0.0));
    let plate = at((60.0, 40.0, 3.0), (0.0, 0.0, 3.0));
    joined(&[foot, plate])
}

#[test]
fn a_plate_on_a_foot_is_not_cut_in_one_go() {
    // The underside of the plate hangs over the foot, and the same report calls the sides
    // undercut: the sides are not cut in one go, so the part gets no thicker-stock hint.
    let b = plate_on_a_foot();
    let a = rated(&b);
    assert!(
        a.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-UNDERCUT"),
        "the sides are undercut"
    );
    assert!(!has(&of(&a, "top"), "thick_stock"), "{:?}", a.setup_hints);
}

#[test]
fn a_low_plate_with_a_channel_in_two_sides_is_not_cut_in_one_go() {
    // A plate 60 x 40 x 10 with a channel 4 x 4 in two sides at mid height: the channel roofs
    // hang over the bottom, and the report calls them undercut (CamCraftLabs#1290, the review of
    // #1298).
    let below = at((60.0, 40.0, 3.0), (0.0, 0.0, 0.0));
    let above = at((60.0, 40.0, 3.0), (0.0, 0.0, 7.0));
    let middle = at((56.0, 40.0, 4.0), (-2.0, 0.0, 3.0));
    let b = joined(&[below, above, middle]);
    let a = rated(&b);
    assert!(
        a.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-UNDERCUT"),
        "the channel roofs are undercut"
    );
    assert!(!has(&of(&a, "top"), "thick_stock"), "{:?}", a.setup_hints);
}

/// A box 80 x 50 x 30 with walls of 1 mm and a 5 mm web in the middle, open at the bottom and
/// at the top, so a tool can cut both pockets (CamCraftLabs#1290, the review of #1298; the lids
/// of the first test part are gone after the review of #1347). The faces of the two pockets: the
/// top pocket is bounded by the inner walls at 17.5 to 30 and by the web at 17.5 (faces 2, 4, 8,
/// 11, 15), the bottom one by the inner walls at 0 to 12.5 and the web at 12.5 (faces 1, 3, 7,
/// 10, 13).
fn housing() -> Brep {
    let wx1 = at((1.0, 50.0, 30.0), (-39.5, 0.0, 0.0));
    let wx2 = at((1.0, 50.0, 30.0), (39.5, 0.0, 0.0));
    let wy1 = at((78.0, 1.0, 30.0), (0.0, -24.5, 0.0));
    let wy2 = at((78.0, 1.0, 30.0), (0.0, 24.5, 0.0));
    let web = at((78.0, 48.0, 5.0), (0.0, 0.0, 12.5));
    joined(&[wx1, wx2, wy1, wy2, web])
}

#[test]
fn jaws_can_crush_a_housing_whose_first_pocket_is_already_cut() {
    // The first setup cuts the top pocket; the second holds the part on the thin walls with the
    // first pocket's air between the jaws, so it gets the hollow hint too (CamCraftLabs#1290, the
    // review of #1298).
    let b = housing();
    let plan = [
        setup("top", 1.0, &[2, 4, 8, 11, 15]),
        setup("bottom", -1.0, &[1, 3, 7, 10, 13]),
    ];
    let all = planned(&b, &plan, &Settings::default());
    // The first setup cuts the hollow: its material still stands between the jaws.
    assert!(!has(&all[0], "hollow"), "{all:?}");
    assert!(has(&all[1], "hollow"), "{all:?}");
}

/// A block 80 x 50 x 30 with a pocket 24 deep from below and walls of 2 mm, a recess 3 deep on
/// top, and the 3 mm web between them (CamCraftLabs#1290, the review of #1347). The part is still
/// nearly solid when the bottom setup starts: only the shallow recess is cut.
fn recess_over_pocket() -> Brep {
    let wx1 = at((2.0, 50.0, 30.0), (-39.0, 0.0, 0.0));
    let wx2 = at((2.0, 50.0, 30.0), (39.0, 0.0, 0.0));
    let wy1 = at((76.0, 2.0, 30.0), (0.0, -24.0, 0.0));
    let wy2 = at((76.0, 2.0, 30.0), (0.0, 24.0, 0.0));
    let web = at((76.0, 46.0, 3.0), (0.0, 0.0, 24.0));
    let front = at((76.0, 13.0, 3.0), (0.0, -16.5, 27.0));
    let back = at((76.0, 13.0, 3.0), (0.0, 16.5, 27.0));
    let left = at((18.0, 20.0, 3.0), (-29.0, 0.0, 27.0));
    let right = at((18.0, 20.0, 3.0), (29.0, 0.0, 27.0));
    joined(&[wx1, wx2, wy1, wy2, web, front, back, left, right])
}

#[test]
fn a_recess_over_a_deep_pocket_is_not_yet_hollow_between_the_jaws() {
    // The plan cuts the top first, then the bottom. When the bottom setup starts, only the 3 mm
    // recess is cut, and the part is still nearly solid: the jaws hold material, not air, so no
    // setup gets the hollow hint (CamCraftLabs#1290, the review of #1347). With the tool from the
    // top only there is no bottom setup, and the bottom one is where the false hint was.
    let b = recess_over_pocket();
    let s = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    let a = analyze("block", &b, &s).expect("analyze");
    assert!(!has(&of(&a, "bottom"), "hollow"), "{:?}", a.setup_hints);
    assert!(
        !a.setup_hints.iter().flatten().any(|h| h.id == "hollow"),
        "{:?}",
        a.setup_hints
    );
}

/// A plate 60 x 40 x 6 with a pocket 3 deep on top and one 1 deep below (CamCraftLabs#1290, the
/// review of #1347). The pocket below is cut after the flip, so it is no hanging side.
fn plate_with_pockets() -> Brep {
    let front = at((60.0, 10.0, 1.0), (0.0, -15.0, 0.0));
    let back = at((60.0, 10.0, 1.0), (0.0, 15.0, 0.0));
    let left = at((15.0, 20.0, 1.0), (-22.5, 0.0, 0.0));
    let right = at((15.0, 20.0, 1.0), (22.5, 0.0, 0.0));
    let middle = at((60.0, 40.0, 2.0), (0.0, 0.0, 1.0));
    let top_front = at((60.0, 10.0, 3.0), (0.0, -15.0, 3.0));
    let top_back = at((60.0, 10.0, 3.0), (0.0, 15.0, 3.0));
    let top_left = at((15.0, 20.0, 3.0), (-22.5, 0.0, 3.0));
    let top_right = at((15.0, 20.0, 3.0), (22.5, 0.0, 3.0));
    joined(&[
        front, back, left, right, middle, top_front, top_back, top_left, top_right,
    ])
}

#[test]
fn a_low_plate_with_a_pocket_below_is_still_cut_in_one_go() {
    // The pocket below is cut by a later setup of the plan, after the flip: the top and all
    // sides are cut in one go, so the top setup keeps the thicker-stock hint (CamCraftLabs#1290,
    // the review of #1347).
    let b = plate_with_pockets();
    let s = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    let a = analyze("plate", &b, &s).expect("analyze");
    assert!(has(&of(&a, "top"), "thick_stock"), "{:?}", a.setup_hints);
    // The pocket below is cut by a later setup, after the flip (CamCraftLabs#1290).
    assert!(a.setup_plan.len() > 1, "{:?}", a.setup_plan);
}
