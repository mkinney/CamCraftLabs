//! The advice of CamCraftLabs#1294: a part that is too long is turned round, a slitting saw for an
//! open slot, a slanted end tilted in the vise, a thread to bolt the part down by, two bores on one
//! line, and the mark on the zero corner. Each one speaks on a part where it helps and is silent on
//! a common one, and none changes a finding or the score.
//! Provenance: our own tests and our own test parts.

#[path = "common/bores.rs"]
mod bores;
mod common;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/housing.rs"]
mod housing;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use bores::{LOWER, UPPER, bored, both_sides};
use common::data;
use drilled::{Cut, Strip, flat, plate, strips};
use housing::housing;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup};
use machinability::settings::{Rotary, four_axis, label, six_axes};
use machinability::{Settings, advice, analyze, hints, hold, holdways, reader, rules};

const UP: V = [0.0, 0.0, 1.0];
const DOWN: V = [0.0, 0.0, -1.0];
const BACK: V = [0.0, 1.0, 0.0];

const ROUND: &str = "turn the part round";
const SAW: &str = "slitting saw: it is straight";
const TILT: &str = "with an angle block under it";
const BOLT: &str = "bolt the part down by it";

fn six() -> Settings {
    turned::from(&six_axes())
}

/// Whether each finding of `rule` has the fix with these words.
fn fixes(b: &Brep, s: &Settings, rule: &str, words: &str) -> Vec<bool> {
    let a = analyze("part", b, s).expect("analyze");
    let of = a.report.findings.iter().filter(|f| f.rule_id == rule);
    let has = |f: &findings::Finding| f.suggestions.iter().any(|g| g.fix.contains(words));
    of.map(has).collect()
}

fn setup(direction: V, faces: &[usize]) -> Setup {
    Setup {
        side: label(direction),
        direction,
        faces: faces.to_vec(),
        hold: Hold::Seat { face: 0 },
    }
}

/// The text of the hint `id` in the setup `i` of `plan`.
fn hint(b: &Brep, plan: &[Setup], i: usize, id: &str, s: &Settings) -> Option<String> {
    let mesh = Mesh::from_brep(b);
    let ways = holdways::advices(b, &mesh, plan, s).expect("advices");
    let hints = hints::hints(b, &mesh, plan, &ways, s);
    let found = hints[i].iter().find(|h| h.id == id);
    found.map(|h| h.text.clone())
}

// Longer than the machine.

/// A bar 40 wide and 20 high with a hole of 8 mm at each of these places along it.
fn bar(long: f64, holes: &[f64]) -> Brep {
    let mut all: Vec<Strip> = Vec::new();
    let mut from = -long / 2.0;
    for x in holes {
        all.push(flat([from, x - 10.0], 20.0, Cut::None));
        all.push(flat([x - 10.0, x + 10.0], 20.0, Cut::Hole([*x, 0.0], 8.0)));
        from = x + 10.0;
    }
    all.push(flat([from, long / 2.0], 20.0, Cut::None));
    strips(&all, 40.0)
}

fn on_travel(b: &Brep, travel: V) -> Vec<bool> {
    let s = Settings {
        travel: Some(travel),
        ..Settings::default()
    };
    fixes(b, &s, "MACH-TRAVEL", ROUND)
}

#[test]
fn a_long_bar_with_work_near_its_ends_is_turned_round() {
    let b = bar(500.0, &[-200.0, 200.0]);
    assert_eq!(on_travel(&b, [300.0, 200.0, 200.0]), [true]);
    // The long axis of the machine may be Y.
    assert_eq!(on_travel(&b, [200.0, 300.0, 200.0]), [true]);
    // It fits: no finding, no advice.
    assert!(on_travel(&b, [600.0, 200.0, 200.0]).is_empty());
}

#[test]
fn a_long_bar_that_one_clamping_reaches_is_not_turned_round() {
    let one: [&[f64]; 5] = [
        &[-200.0],
        &[-200.0, -100.0],
        &[0.0],
        &[-20.0, 20.0],
        // From neither end, but with both ends past the table.
        &[-130.0, 130.0],
    ];
    for holes in one {
        let found = on_travel(&bar(500.0, holes), [300.0, 200.0, 200.0]);
        assert_eq!(found, [false], "{holes:?}");
    }
}

#[test]
fn a_part_that_two_clampings_do_not_reach_is_not_turned_round() {
    let ends = [-200.0, 200.0];
    // The two ends do not meet in the middle, so no hole finds the part again.
    assert_eq!(
        on_travel(&bar(500.0, &ends), [250.0, 200.0, 200.0]),
        [false]
    );
    // Too wide, and too high, for the machine as well.
    assert_eq!(on_travel(&bar(500.0, &ends), [300.0, 30.0, 200.0]), [false]);
    assert_eq!(on_travel(&bar(500.0, &ends), [300.0, 200.0, 15.0]), [false]);
    // A window that is longer than one clamping reaches.
    let window = plate((500.0, 40.0, 20.0), Cut::Window(400.0, 20.0));
    assert_eq!(on_travel(&window, [300.0, 200.0, 200.0]), [false]);
    // Nothing to cut but the stock.
    assert_eq!(on_travel(&bar(500.0, &[]), [300.0, 200.0, 200.0]), [false]);
}

// A slot for a saw.

/// Two blocks 20 wide and `tall` high with a gap between them, over a floor 4 high.
fn slot(gap: f64, tall: [f64; 2]) -> Brep {
    let (a, b) = (gap / 2.0, gap / 2.0 + 20.0);
    let low = flat([-a, a], 4.0, Cut::None);
    let left = flat([-b, -a], tall[0], Cut::None);
    strips(&[left, low, flat([a, b], tall[1], Cut::None)], 50.0)
}

#[test]
fn a_saw_cuts_a_slot_that_is_open_at_both_ends() {
    let s = Settings::default();
    for rule in ["MACH-DEEP-NARROW", "MACH-SMALL-FEATURE"] {
        assert_eq!(fixes(&slot(4.0, [30.0; 2]), &s, rule, SAW), [true]);
        let turned = turned::turn(&slot(4.0, [30.0; 2]), 30.0);
        assert_eq!(fixes(&turned, &s, rule, SAW), [true], "turned");
    }
    // Wide enough for an end mill: no finding.
    let wide = fixes(&slot(20.0, [30.0; 2]), &s, "MACH-DEEP-NARROW", SAW);
    assert!(wide.is_empty());
}

#[test]
fn a_wide_slot_is_not_for_a_saw() {
    let s = Settings::default();
    for (gap, tall, saw) in [
        (6.0, 50.0, true),
        (7.0, 60.0, false),
        (12.0, 80.0, false),
        (40.0, 204.0, false),
    ] {
        let found = fixes(&slot(gap, [tall; 2]), &s, "MACH-DEEP-NARROW", SAW);
        assert_eq!(found, [saw], "{gap}");
    }
}

#[test]
fn a_saw_does_not_fit_a_closed_slot_or_under_a_higher_wall() {
    let s = Settings::default();
    let o = shapes::rect(80.0, 50.0);
    let mut closed = shapes::Shape::default();
    closed.plane(DOWN, vec![shapes::down(&o, 0.0)]);
    shapes::walls(&mut closed, &o, &o, 0.0, 30.0);
    shapes::pocket(&mut closed, &o, &shapes::rect(40.0, 4.0), 30.0, 26.0);
    let found = fixes(&closed.done(), &s, "MACH-DEEP-NARROW", SAW);
    assert_eq!(found, [false]);
    let found = fixes(&slot(4.0, [30.0, 45.0]), &s, "MACH-DEEP-NARROW", SAW);
    assert_eq!(found, [false]);
}

// A slanted end.

/// A wedge 40 long whose top rises from 20 to 35 mm: 20.6 degrees.
fn wedge(wide: f64) -> Brep {
    let tall = [20.0, 35.0];
    let x = [-20.0, 20.0];
    strips(
        &[Strip {
            x,
            tall,
            cut: Cut::None,
        }],
        wide,
    )
}

#[test]
fn a_wedge_is_tilted_in_the_vise() {
    let s = Settings::default();
    assert_eq!(fixes(&wedge(50.0), &s, "MACH-ODD-ANGLE", TILT), [true]);
    // Two sides 150 apart: this vise does not take them.
    assert_eq!(fixes(&wedge(150.0), &s, "MACH-ODD-ANGLE", TILT), [false]);
}

#[test]
fn a_slope_beside_a_higher_step_is_no_end() {
    let tall = [20.0, 35.0];
    let x = [-20.0, 20.0];
    let slope = Strip {
        x,
        tall,
        cut: Cut::None,
    };
    let b = strips(&[slope, flat([20.0, 40.0], 60.0, Cut::None)], 50.0);
    let found = fixes(&b, &Settings::default(), "MACH-ODD-ANGLE", TILT);
    assert_eq!(found, [false]);
}

// A thread to bolt the part down by.

/// Whether the second setup, which nothing holds, gets the advice.
fn bolted(b: &Brep, first: V) -> bool {
    let (rules, mesh, s) = (rules::rules().expect("rules"), Mesh::from_brep(b), six());
    let last = Setup {
        hold: Hold::None,
        ..setup(DOWN, &[0])
    };
    let plan = [setup(first, &[5]), last];
    let mut hits = hold::check(&rules, b, &plan, &s);
    assert_eq!(hits.len(), 1);
    advice::add(&rules, (b, &mesh), &s, (&[], &plan), &mut hits);
    let mut fixes = hits[0].finding.suggestions.iter();
    fixes.any(|g| g.fix.contains(BOLT))
}

#[test]
fn a_part_that_nothing_holds_is_bolted_down_by_a_thread() {
    let b = shapes::block(60.0, 40.0, 30.0, 0.0);
    assert!(bolted(&b, UP));
    // The first setup does not see the underside.
    assert!(!bolted(&b, BACK));
    // Too thin for a flat and a thread.
    assert!(!bolted(&shapes::block(60.0, 40.0, 5.0, 0.0), UP));
}

// Two bores on one line.

fn line(b: &Brep, s: &Settings) -> Option<String> {
    let plan = [setup(UP, &[UPPER]), setup(DOWN, &[LOWER])];
    assert_eq!(hint(b, &plan, 0, "one_line", s), None);
    hint(b, &plan, 1, "one_line", s)
}

#[test]
fn two_blind_bores_on_one_line_may_end_up_out_of_line() {
    let b = bored((22.0, 10.0), (22.0, 10.0));
    let text = line(&b, &six()).expect("the hint");
    assert!(text.contains("(faces 6 and 7)"), "{text}");
    assert!(text.contains("nothing between them"), "{text}");
    // The plan of the rating comes to the same two setups.
    let a = analyze("part", &b, &six()).expect("analyze");
    let of = |h: &Vec<hints::Hint>| h.iter().any(|h| h.id == "one_line");
    let told: Vec<bool> = a.setup_hints.iter().map(of).collect();
    assert_eq!(told, [false, true], "{:?}", a.setup_directions);
}

#[test]
fn a_stepped_hole_is_bored_from_its_wide_side() {
    let b = bored((30.0, 15.0), (20.0, 25.0));
    let text = line(&b, &six()).expect("the hint");
    assert!(text.contains("Bore both in the top setup"), "{text}");
    // The rating cuts it all from the top already: nothing to say.
    let a = analyze("part", &b, &six()).expect("analyze");
    let told = a.setup_hints.iter().flatten().any(|h| h.id == "one_line");
    assert!(!told, "{:?}", a.setup_directions);
}

#[test]
fn of_two_bores_of_nearly_one_size_the_wider_one_is_towards_the_tool() {
    for (top, bottom) in [(22.0, 20.0), (52.0, 47.0)] {
        let b = bored((top, 15.0), (bottom, 25.0));
        let text = line(&b, &six()).expect("the hint");
        assert!(text.contains("Bore both in the top setup"), "{text}");
    }
}

#[test]
fn two_pockets_with_round_ends_are_no_bores() {
    // The round ends of the two pockets lie on one axis, half a turn each.
    let b = both_sides(&housing(&[[15.0; 4]]));
    let a = analyze("part", &b, &six()).expect("analyze");
    assert_eq!(a.setup_directions, ["top", "bottom"]);
    let told: Vec<&hints::Hint> = a.setup_hints.iter().flatten().collect();
    assert!(told.iter().all(|h| h.id != "one_line"), "{told:?}");
}

#[test]
fn a_screw_hole_and_a_rotary_table_need_no_line() {
    // The head of an M10 screw: only one of the two is wide.
    assert_eq!(line(&bored((18.0, 11.0), (11.0, 29.0)), &six()), None);
    let s = turned::from(&four_axis(Rotary::A, false));
    assert_eq!(line(&bored((22.0, 10.0), (22.0, 10.0)), &s), None);
}

// The zero corner.

/// The hint of the first setup, which cuts all but the outside; the second cuts the bottom.
fn mark(b: &Brep, s: &Settings) -> Option<String> {
    let stock = b.stock_faces();
    let inside: Vec<usize> = (0..stock.len()).filter(|f| !stock[*f]).collect();
    let under = b.faces.iter().find(|f| f.normal[2] < -0.5).expect("bottom");
    let plan = [setup(UP, &inside), setup(DOWN, &[under.id])];
    assert_eq!(hint(b, &plan, 1, "mark_corner", s), None);
    hint(b, &plan, 0, "mark_corner", s)
}

#[test]
fn a_part_that_is_almost_the_same_both_ways_gets_a_mark() {
    let b = housing(&[[4.0, 4.0, 1.0, 4.0]]);
    let text = mark(&b, &six()).expect("the hint");
    assert!(text.contains("in the bottom setup"), "{text}");
    assert!(text.contains("Mark the zero corner"), "{text}");
    for deg in [17.0, 45.0, 90.0] {
        assert_eq!(mark(&turned::turn(&b, deg), &six()).as_ref(), Some(&text));
    }
    let s = turned::from(&four_axis(Rotary::A, false));
    assert_eq!(mark(&b, &s), None);
}

#[test]
fn a_part_that_is_the_same_or_plainly_different_gets_no_mark() {
    assert_eq!(mark(&housing(&[[4.0; 4]]), &six()), None);
    // One hole near an end: nobody takes the one end for the other.
    assert_eq!(mark(&bar(100.0, &[-30.0]), &six()), None);
    // The outline is not the same turned half round.
    let steps = strips(
        &[
            flat([0.0, 40.0], 20.0, Cut::Window(20.0, 20.0)),
            flat([40.0, 60.0], 10.0, Cut::None),
        ],
        40.0,
    );
    assert_eq!(mark(&steps, &six()), None);
}

// All of them.

#[test]
fn common_parts_stay_silent() {
    let words = [ROUND, SAW, TILT, BOLT];
    for name in [
        "plain_block",
        "clean",
        "thin_wall",
        "round_bar",
        "through_holes",
    ] {
        let path = data(&format!("parts/{name}.brep.json"));
        let b = reader::load(&path).expect("load");
        for s in [&Settings::default(), &six()] {
            let a = analyze("part", &b, s).expect("analyze");
            let hints = a.setup_hints.iter().flatten();
            let new = hints.filter(|h| h.id == "one_line" || h.id == "mark_corner");
            assert_eq!(new.count(), 0, "{name}");
            let fixes = a.report.findings.iter().flat_map(|f| &f.suggestions);
            let mut fixes = fixes.filter(|g| words.iter().any(|w| g.fix.contains(w)));
            assert!(fixes.next().is_none(), "{name}");
        }
    }
}
