//! The order of work as a way out (CamCraftLabs#1291): drill before the slope or the side is cut,
//! the room under a through hole, and the piece that comes free. Each one speaks on a part where it
//! helps and is silent on a common one, and none changes a finding or the score.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use drilled::{Cut, Strip, flat, plate, strips};
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, hints, holdways, reader};

const FIRST: &str = "drill this hole first";
const SLANTED: &str = "MACH-HOLE-SLANTED";
const EDGE: &str = "MACH-HOLE-EDGE";

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn rated(b: &Brep, s: &Settings) -> Analysis {
    analyze("part", b, s).expect("analyze")
}

/// Whether each finding of `rule` says to drill first.
fn told(b: &Brep, rule: &str, s: &Settings) -> Vec<bool> {
    let a = rated(b, s);
    let all = a.report.findings.iter().filter(|f| f.rule_id == rule);
    all.map(|f| f.suggestions.iter().any(|g| g.fix.contains(FIRST)))
        .collect()
}

fn plain(b: &Brep, rule: &str) -> Vec<bool> {
    told(b, rule, &Settings::default())
}

/// The text of the hint `id` in the only setup of the plan.
fn hint(b: &Brep, id: &str, s: &Settings) -> Option<String> {
    let a = rated(b, s);
    assert_eq!(a.setup_hints.len(), 1);
    let found = a.setup_hints[0].iter().find(|h| h.id == id);
    found.map(|h| h.text.clone())
}

fn with_tool(diameter: f64) -> Settings {
    Settings {
        tool_min_radius: diameter / 2.0,
        ..Settings::default()
    }
}

/// A wedge of 30 degrees, 20 long and `tall` high at its high end, with a D5 hole right through.
fn wedge(tall: f64) -> Strip {
    let rise = 20.0 * 30.0_f64.to_radians().tan();
    Strip {
        x: [-10.0, 10.0],
        tall: [tall - rise, tall],
        cut: Cut::Hole([0.0, 0.0], 5.0),
    }
}

#[test]
fn a_hole_through_a_wedge_is_drilled_before_the_slope_is_cut() {
    // The block is 15 high: 3 x 5 mm, just within the deep hole limit.
    assert_eq!(plain(&strips(&[wedge(15.0)], 30.0), SLANTED), [true]);
}

#[test]
fn a_hole_that_is_too_deep_from_the_top_of_the_block_is_not_drilled_first() {
    assert_eq!(plain(&strips(&[wedge(16.0)], 30.0), SLANTED), [false]);
    // The hole is as long as in the first wedge, but the block beside it is higher.
    let high = flat([10.0, 30.0], 40.0, Cut::None);
    let b = strips(&[wedge(15.0), high], 30.0);
    assert_eq!(plain(&b, SLANTED), [false]);
    // D6.3 in a block 20 high: 3.2 x D from the slope. It is not told to come from the bottom.
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    assert_eq!(told(&part("odd_hole"), SLANTED, &six), [false]);
    // One hole that is good and one that is too deep share a finding card: it stays silent.
    let other = Strip {
        x: [-30.0, -10.0],
        tall: [15.0 - 11.547, 15.0],
        cut: Cut::Hole([-20.0, 0.0], 4.0),
    };
    let b = strips(&[other, wedge(15.0)], 30.0);
    let told = plain(&b, SLANTED);
    assert_eq!(told, [false, false]);
}

#[test]
fn a_hole_is_drilled_only_along_a_tool_direction() {
    let side = Settings {
        directions: vec![[1.0, 0.0, 0.0]],
        ..Settings::default()
    };
    let b = strips(&[wedge(15.0)], 30.0);
    assert_eq!(told(&b, SLANTED, &side), [false]);
}

/// A block 15 high with a D6 hole, 0.5 mm from its right side; beside it a step, 5 high.
fn beside_a_step(step: bool) -> Brep {
    let block = flat([-20.0, 0.0], 15.0, Cut::Hole([-3.5, 0.0], 6.0));
    let low = flat([0.0, 20.0], 5.0, Cut::None);
    let all = [block, low];
    strips(if step { &all } else { &all[..1] }, 30.0)
}

#[test]
fn a_hole_beside_a_side_that_is_cut_is_drilled_first() {
    assert_eq!(plain(&beside_a_step(true), EDGE), [true]);
    // The side is a face of the block: no material stands there.
    let b = beside_a_step(false);
    assert_eq!(plain(&b, EDGE), [false]);
    // With the sides of the stock to cut, there is some.
    let more = Settings {
        machine_stock_faces: true,
        ..Settings::default()
    };
    assert_eq!(told(&b, EDGE, &more), [true]);
}

#[test]
fn the_edge_distance_of_a_joint_and_two_near_holes_get_no_order_of_work() {
    // 3 mm of wall: a note about the strength of the joint.
    let block = flat([-20.0, 0.0], 15.0, Cut::Hole([-6.0, 0.0], 6.0));
    let low = flat([0.0, 20.0], 5.0, Cut::None);
    assert_eq!(plain(&strips(&[block, low], 30.0), EDGE), [false]);
    let left = flat([-20.0, 0.0], 15.0, Cut::Hole([-3.25, 0.0], 6.0));
    let right = flat([0.0, 20.0], 15.0, Cut::Hole([3.25, 0.0], 6.0));
    assert_eq!(plain(&strips(&[left, right], 30.0), EDGE), [false]);
}

#[test]
fn only_the_holes_near_the_jaws_need_room_below() {
    // The jaws close on the short way, 40 mm.
    let near = flat([-40.0, 0.0], 20.0, Cut::Hole([-20.0, 14.0], 6.0));
    let middle = flat([0.0, 40.0], 20.0, Cut::Hole([20.0, 0.0], 6.0));
    let both = strips(&[near, middle], 40.0);
    let s = Settings::default();
    let text = hint(&both, "room_below", &s).expect("the hint");
    let wall = both.faces.iter().find(|f| f.concave == Some(true));
    let wall = wall.expect("a hole").id;
    let want = format!("close to the jaws (face {wall}): keep the parallels clear");
    assert!(text.contains(&want), "{text}");
    let b = plate((80.0, 40.0, 20.0), Cut::Hole([0.0, 0.0], 6.0));
    assert_eq!(hint(&b, "room_below", &s), None);
    // A blind hole does not come out.
    assert_eq!(hint(&part("deep_hole"), "room_below", &s), None);
}

#[test]
fn every_through_hole_over_a_plate_needs_room_below() {
    let b = plate((80.0, 60.0, 2.0), Cut::Hole([0.0, 0.0], 6.0));
    let text = hint(&b, "room_below", &Settings::default()).expect("the hint");
    assert!(
        text.contains("leave room for the drill in the plate"),
        "{text}"
    );
}

fn setup(side: &str, z: f64, faces: &[usize]) -> Setup {
    Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::Seat { face: 0 },
    }
}

/// Whether each setup of `plan` has the hint `id`.
fn planned(b: &Brep, plan: &[Setup], id: &str) -> Vec<bool> {
    let (mesh, s) = (Mesh::from_brep(b), Settings::default());
    let ways = holdways::advices(b, &mesh, plan, &s).expect("advices");
    let hints = hints::hints(b, &mesh, plan, &ways, &s);
    let has = |h: &Vec<hints::Hint>| h.iter().any(|h| h.id == id);
    hints.iter().map(has).collect()
}

#[test]
fn only_the_setup_that_drills_a_hole_needs_room_below() {
    let b = part("through_holes");
    let holes = [6, 7, 8, 9];
    let plan = [setup("top", 1.0, &holes), setup("bottom", -1.0, &holes)];
    assert_eq!(planned(&b, &plan, "room_below"), [true, false]);
}

#[test]
fn a_window_much_wider_than_the_tool_leaves_a_loose_piece() {
    // A 60 x 40 mm window in a 10 mm plate: a 10 mm tool leaves a piece of 40 x 20 mm.
    let b = plate((100.0, 80.0, 10.0), Cut::Window(60.0, 40.0));
    let text = hint(&b, "loose_window", &with_tool(10.0)).expect("the hint");
    assert!(
        text.contains("cut (faces 1, 2, 3 and 4), its middle"),
        "{text}"
    );
    // It is the first hint: a loose piece can fly.
    let a = rated(&b, &with_tool(10.0));
    assert_eq!(a.setup_hints[0][0].id, "loose_window");
    // A tool that is not much narrower than the window clears it all.
    assert_eq!(hint(&b, "loose_window", &with_tool(20.0)), None);
}

#[test]
fn a_small_window_a_drilled_hole_and_a_pocket_leave_no_loose_piece() {
    let s = Settings::default();
    for cut in [Cut::Window(12.0, 40.0), Cut::Hole([0.0, 0.0], 30.0)] {
        let b = plate((100.0, 80.0, 10.0), cut);
        assert_eq!(hint(&b, "loose_window", &s), None);
    }
    let pocket = shapes::block(100.0, 80.0, 20.0, 10.0);
    assert_eq!(hint(&pocket, "loose_window", &s), None);
    // A bore over the largest drill is milled.
    let bore = plate((100.0, 80.0, 10.0), Cut::Hole([0.0, 0.0], 40.0));
    assert!(hint(&bore, "loose_window", &s).is_some());
}

#[test]
fn the_piece_comes_free_in_the_last_setup_that_cuts_the_window() {
    let b = plate((100.0, 80.0, 10.0), Cut::Window(60.0, 40.0));
    let walls = [1, 2, 3, 4];
    let plan = [setup("top", 1.0, &walls), setup("bottom", -1.0, &walls)];
    assert_eq!(planned(&b, &plan, "loose_window"), [false, true]);
}

#[test]
fn a_part_that_is_cut_out_of_a_plate_comes_free() {
    let whole = Settings {
        machine_stock_faces: true,
        ..Settings::default()
    };
    let b = shapes::block(80.0, 50.0, 10.0, 0.0);
    assert!(hint(&b, "loose_part", &whole).is_some());
    // The sides are those of the stock.
    assert_eq!(hint(&b, "loose_part", &Settings::default()), None);
    // Taller than wide: a block, not a plate.
    let tall = shapes::block(40.0, 40.0, 60.0, 0.0);
    assert_eq!(hint(&tall, "loose_part", &whole), None);
}

#[test]
fn common_parts_stay_silent() {
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    for name in ["plain_block", "clean", "thin_wall", "round_bar"] {
        for s in [&Settings::default(), &six] {
            let a = rated(&part(name), s);
            let mut all = a.setup_hints.iter().flatten();
            let new = ["loose_window", "loose_part", "room_below"];
            assert!(!all.any(|h| new.contains(&h.id.as_str())), "{name}");
        }
    }
}

#[test]
fn a_hint_is_no_finding_and_costs_no_points() {
    let b = plate((100.0, 80.0, 10.0), Cut::Hole([0.0, 0.0], 40.0));
    let a = rated(&b, &Settings::default());
    assert!(!a.setup_hints[0].is_empty());
    let words = ["comes free", "comes out below"];
    let said = |f: &findings::Finding| words.iter().any(|w| f.why.text.contains(w));
    assert!(!a.report.findings.iter().any(said));
}
