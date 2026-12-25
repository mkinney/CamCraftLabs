//! The hints of CamCraftLabs#1292: a setup for almost nothing, how to find the part again after it
//! is turned over, and the one spot that forces a small tool. Each one speaks on a part where it
//! helps and is silent on a common one, and none changes a finding or the score.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/housing.rs"]
mod housing;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use drilled::{Cut, flat, plate, strips};
use housing::{chamfered, corner, housing, on_its_side};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup};
use machinability::settings::{Rotary, four_axis, label, six_axes};
use machinability::{Analysis, Settings, analyze, hints, holdways, reader};

const UP: V = [0.0, 0.0, 1.0];
const DOWN: V = [0.0, 0.0, -1.0];
const BACK: V = [0.0, 1.0, 0.0];
const NEW: [&str; 3] = ["small_setup", "find_again", "one_tool"];

fn six() -> Settings {
    turned::from(&six_axes())
}

fn stored(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn rated(b: &Brep, s: &Settings) -> Analysis {
    analyze("part", b, s).expect("analyze")
}

/// The text of the hint `id` for each setup that has it, with the side of the setup.
fn told(a: &Analysis, id: &str) -> Vec<(String, String)> {
    let all = a.setup_plan.iter().zip(&a.setup_hints);
    all.flat_map(|(p, h)| h.iter().map(move |h| (p.side.clone(), h)))
        .filter(|(_, h)| h.id == id)
        .map(|(side, h)| (side, h.text.clone()))
        .collect()
}

fn setup(direction: V, faces: &[usize]) -> Setup {
    Setup {
        side: label(direction),
        direction,
        faces: faces.to_vec(),
        hold: Hold::Seat { face: 0 },
    }
}

/// The text of the hint `id` in the last setup of `plan`.
fn last(b: &Brep, plan: &[Setup], id: &str, s: &Settings) -> Option<String> {
    let mesh = Mesh::from_brep(b);
    let ways = holdways::advices(b, &mesh, plan, s).expect("advices");
    let hints = hints::hints(b, &mesh, plan, &ways, s);
    let found = hints.last()?.iter().find(|h| h.id == id);
    found.map(|h| h.text.clone())
}

fn small(b: &Brep, plan: &[Setup]) -> Option<String> {
    last(b, plan, "small_setup", &six())
}

fn again(b: &Brep, plan: &[Setup]) -> Option<String> {
    last(b, plan, "find_again", &six())
}

// A setup for almost nothing.

/// All is cut from the top; the bottom has only the chamfers.
fn only_chamfers() -> [Setup; 2] {
    [setup(UP, &[5, 6, 7, 8, 9]), setup(DOWN, &[1, 2, 3, 4])]
}

#[test]
fn a_setup_for_the_chamfers_of_the_bottom_edge_gives_the_ways_out() {
    let text = small(&chamfered((80.0, 50.0, 12.0), 1.0, 1.0), &only_chamfers());
    let text = text.expect("the hint");
    assert!(
        text.contains("only for chamfers (faces 1, 2, 3 and 4)"),
        "{text}"
    );
    assert!(text.contains("may cut them in the top setup"), "{text}");
    assert!(text.contains("by hand with a file"), "{text}");
}

#[test]
fn the_plan_of_the_rating_finds_the_setup_for_chamfers() {
    let b = chamfered((80.0, 50.0, 12.0), 1.0, 1.0);
    let a = rated(&b, &six());
    assert_eq!(a.setup_directions, ["top", "bottom"]);
    let all = told(&a, "small_setup");
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, "bottom");
    assert!(all[0].1.contains("in the top setup"), "{all:?}");
    // Nothing to find again for a setup that can be saved.
    assert!(told(&a, "find_again").is_empty());
}

#[test]
fn a_back_chamfer_tool_is_not_offered_where_it_cannot_reach_or_does_not_fit() {
    // 63 degrees from the tool, not 45.
    let steep = chamfered((80.0, 50.0, 12.0), 2.0, 1.0);
    let text = small(&steep, &only_chamfers()).expect("the hint");
    assert!(!text.contains("back-chamfer"), "{text}");
    // From the side of another setup it is no back chamfer.
    let b = chamfered((80.0, 50.0, 12.0), 1.0, 1.0);
    let plan = [setup(BACK, &[7]), setup(DOWN, &[1, 2, 3, 4])];
    let text = small(&b, &plan).expect("the hint");
    assert!(!text.contains("back-chamfer"), "{text}");
}

#[test]
fn a_setup_with_other_work_and_a_single_setup_are_no_waste() {
    let b = chamfered((80.0, 50.0, 12.0), 1.0, 1.0);
    let more = [setup(UP, &[5]), setup(DOWN, &[0, 1, 2, 3, 4])];
    assert_eq!(small(&b, &more), None);
    assert_eq!(small(&b, &[setup(DOWN, &[1, 2, 3, 4])]), None);
}

/// A block `tall` high with a hole of 8 mm from the front to the back in its middle.
fn drilled_through(tall: f64) -> (Brep, usize) {
    let b = on_its_side(&plate((80.0, tall, 20.0), Cut::Hole([0.0, 0.0], 8.0)));
    let wall = b.faces.iter().find(|f| f.concave == Some(true));
    let wall = wall.expect("the hole").id;
    (b, wall)
}

#[test]
fn a_side_hole_can_be_an_open_slot_when_it_is_not_too_deep() {
    let (b, wall) = drilled_through(30.0);
    let plan = [setup(UP, &[]), setup(BACK, &[wall])];
    let text = small(&b, &plan).expect("the hint");
    assert!(
        text.contains(&format!("only for one side hole (face {wall})")),
        "{text}"
    );
    assert!(text.contains("open to the top side saves it"), "{text}");
    // A slot 8 wide in a block 60 high is 34 deep: more than 4 x its width.
    let (b, wall) = drilled_through(60.0);
    let plan = [setup(UP, &[]), setup(BACK, &[wall])];
    let text = small(&b, &plan).expect("the hint");
    assert!(!text.contains("slot"), "{text}");
    assert!(text.contains("drill it by hand"), "{text}");
}

#[test]
fn a_thread_and_a_hole_under_the_smallest_tool_are_no_slot() {
    let (b, wall) = drilled_through(30.0);
    let plan = [setup(UP, &[]), setup(BACK, &[wall])];
    let thick = Settings {
        tool_min_radius: 5.0,
        ..six()
    };
    let named = Settings {
        hole_threads: vec![machinability::tapped::NamedThread {
            face: wall,
            thread: "M10x1.5".into(),
        }],
        ..six()
    };
    for s in [thick, named] {
        let text = last(&b, &plan, "small_setup", &s).expect("the hint");
        assert!(!text.contains("slot"), "{text}");
    }
}

#[test]
fn a_stored_part_with_one_side_hole_gets_the_hint_from_its_own_plan() {
    let path = data("../mold/examples/housing-side-hole.brep.json");
    let b = reader::load(&path).expect("load");
    let all = told(&rated(&b, &six()), "small_setup");
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, "front");
    assert!(
        all[0].1.contains("only for one side hole (face 15)"),
        "{all:?}"
    );
}

#[test]
fn two_holes_and_a_hole_along_the_other_setup_are_no_side_hole() {
    let b = stored("through_holes");
    let two = [setup(UP, &[5]), setup(BACK, &[6, 7])];
    assert_eq!(small(&b, &two), None);
    // The hole looks to the bottom, against the top setup.
    let below = [setup(UP, &[5]), setup(DOWN, &[6])];
    assert_eq!(small(&b, &below), None);
}

#[test]
fn a_rotary_table_does_not_turn_the_part_over() {
    let (b, wall) = drilled_through(30.0);
    let plan = [setup(UP, &[]), setup(BACK, &[wall])];
    let s = turned::from(&four_axis(Rotary::A, false));
    assert_eq!(last(&b, &plan, "small_setup", &s), None);
    let plan = [setup(UP, &[5]), setup(DOWN, &[0])];
    assert_eq!(last(&b, &plan, "find_again", &s), None);
}

// The part after it is turned over.

#[test]
fn the_two_holes_that_are_farthest_apart_take_the_pins() {
    let b = stored("through_holes");
    let plan = [setup(UP, &[6, 7, 8, 9]), setup(DOWN, &[0])];
    let text = again(&b, &plan).expect("the hint");
    // D6 holes at (15, 8) and (-15, -8): the diagonal is 34 mm.
    assert!(text.contains("(faces 6 and 8, 34.0 mm)"), "{text}");
    assert!(text.contains("a round pin in one, a relieved"), "{text}");
    assert!(text.contains("Ream or bore both holes"), "{text}");
    // The first setup has nothing to find again.
    assert_eq!(again(&b, &plan[..1]), None);
    // The same two holes in a part that lies turned in the file.
    for deg in [17.0, 45.0, 90.0] {
        assert_eq!(again(&turned::turn(&b, deg), &plan).as_ref(), Some(&text));
    }
}

#[test]
fn without_two_such_holes_the_same_two_edges_count() {
    let b = stored("through_holes");
    let edges = |plan: &[Setup]| {
        let text = again(&b, plan).expect("the hint");
        assert!(
            text.contains("the same two edges both times (faces"),
            "{text}"
        );
        assert!(!text.contains("pin"), "{text}");
    };
    // One hole, and two that the second setup still cuts.
    edges(&[setup(UP, &[6]), setup(DOWN, &[0])]);
    edges(&[setup(UP, &[6, 8]), setup(DOWN, &[0, 6, 8])]);
    // Two holes near each other in a long plate.
    let near = |x: f64| flat([x - 10.0, x + 10.0], 10.0, Cut::Hole([x, 0.0], 6.0));
    let b = strips(
        &[near(0.0), near(20.0), flat([30.0, 90.0], 10.0, Cut::None)],
        40.0,
    );
    let round = b.faces.iter().filter(|f| f.concave == Some(true));
    let round: Vec<usize> = round.map(|f| f.id).collect();
    let text = again(&b, &[setup(UP, &round), setup(DOWN, &[])]);
    assert_eq!(text, None, "a setup that cuts nothing");
    let under = b.faces.iter().find(|f| f.normal[2] < -0.5).expect("bottom");
    let text = again(&b, &[setup(UP, &round), setup(DOWN, &[under.id])]);
    assert!(text.expect("the hint").contains("two edges"));
}

#[test]
fn a_tap_drill_hole_takes_no_pin() {
    // D5 is the tap drill of M6.
    let at = |x: f64| flat([x - 20.0, x + 20.0], 10.0, Cut::Hole([x, 0.0], 5.0));
    let b = strips(&[at(0.0), at(40.0)], 40.0);
    let round = b.faces.iter().filter(|f| f.concave == Some(true));
    let round: Vec<usize> = round.map(|f| f.id).collect();
    let under = b.faces.iter().find(|f| f.normal[2] < -0.5).expect("bottom");
    let text = again(&b, &[setup(UP, &round), setup(DOWN, &[under.id])]);
    assert!(!text.expect("the hint").contains("pin"));
}

#[test]
fn a_part_turned_on_its_side_and_round_stock_have_no_two_edges() {
    let b = stored("through_holes");
    assert_eq!(again(&b, &[setup(UP, &[5]), setup(BACK, &[4])]), None);
    let bar = shapes::disc(40.0, 20.0);
    assert_eq!(again(&bar, &[setup(UP, &[2]), setup(DOWN, &[0])]), None);
}

// The one tight spot.

fn tight(b: &Brep, s: &Settings) -> Option<String> {
    let all = told(&rated(b, s), "one_tool");
    assert!(all.len() < 2, "{all:?}");
    all.into_iter().next().map(|(_, text)| text)
}

#[test]
fn one_forgotten_corner_is_named_with_both_tools() {
    let b = housing(&[[4.0, 4.0, 1.0, 4.0]]);
    let text = tight(&b, &Settings::default()).expect("the hint");
    let face = corner(&b, 1.0)[0];
    let want = format!("a tool of 2.0 mm or less (face {face})");
    assert!(text.contains(&want), "{text}");
    assert!(text.contains("take one of up to 8.0 mm"), "{text}");
    assert!(text.contains("from a step of 2 x, our own limit"), "{text}");
    for deg in [17.0, 45.0] {
        let turned = turned::rated(&b, &[UP], deg);
        assert_eq!(told(&turned, "one_tool"), [("top".into(), text.clone())]);
    }
}

#[test]
fn equal_corners_and_a_small_step_have_no_tight_spot() {
    let s = Settings::default();
    for radii in [[4.0; 4], [1.0; 4], [2.5, 4.0, 4.0, 4.0]] {
        assert_eq!(tight(&housing(&[radii]), &s), None, "{radii:?}");
    }
    // R4 takes a tool that is thicker than the smallest one of the settings.
    assert_eq!(tight(&housing(&[[10.0, 10.0, 4.0, 10.0]]), &s), None);
}

#[test]
fn small_corners_in_two_pockets_are_not_one_spot() {
    let one = [4.0, 4.0, 1.0, 4.0];
    let s = Settings::default();
    assert_eq!(tight(&housing(&[one, one]), &s), None);
    let text = tight(&housing(&[one, [4.0; 4]]), &s).expect("the hint");
    assert!(text.contains("2.0 mm or less (face "), "{text}");
    // All corners of one pocket are one spot beside another pocket.
    let b = housing(&[[1.0; 4], [4.0; 4]]);
    let text = tight(&b, &s).expect("the hint");
    assert!(text.contains("(faces "), "{text}");
}

#[test]
fn a_sharp_corner_is_told_by_its_finding_alone() {
    let a = rated(&stored("sharp_corner"), &Settings::default());
    let sharp = |f: &findings::Finding| f.rule_id == "MACH-SHARP-CORNER";
    assert!(a.report.findings.iter().any(sharp));
    assert!(told(&a, "one_tool").is_empty());
}

// All of them.

#[test]
fn common_parts_stay_silent() {
    for name in ["plain_block", "clean", "thin_wall", "round_bar", "undercut"] {
        for s in [&Settings::default(), &six()] {
            let a = rated(&stored(name), s);
            for id in NEW {
                assert!(told(&a, id).is_empty(), "{name}: {id}");
            }
        }
    }
}

#[test]
fn a_hint_is_no_finding_and_stands_after_the_ones_about_danger() {
    let b = housing(&[[4.0, 4.0, 1.0, 4.0]]);
    let whole = Settings {
        machine_stock_faces: true,
        ..Settings::default()
    };
    let a = rated(&b, &whole);
    let ids: Vec<&str> = a.setup_hints[0].iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids[..2], ["loose_part", "one_tool"], "{ids:?}");
    let said = |f: &findings::Finding| f.why.text.contains("Only one spot");
    assert!(!a.report.findings.iter().any(said));
}
