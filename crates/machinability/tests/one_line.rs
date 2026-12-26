//! Two bores on one line that are cut from two sides (CamCraftLabs#1294): the hint names a setup only
//! when a tool gets to both bores from there, and is silent for all that is no such pair.
//! Provenance: our own tests and our own test parts.

#[path = "common/bores.rs"]
mod bores;
#[path = "common/housing.rs"]
mod housing;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use bores::{LOWER, UPPER, bored, both_sides, shouldered};
use housing::housing;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup};
use machinability::settings::{Rotary, four_axis, label, six_axes};
use machinability::{Settings, analyze, hints, holdways};

const UP: V = [0.0, 0.0, 1.0];
const DOWN: V = [0.0, 0.0, -1.0];

fn six() -> Settings {
    turned::from(&six_axes())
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
fn a_shoulder_between_two_seats_is_never_bored_away() {
    for (top, between, bottom) in [
        (22.0, 20.0, 35.0),
        (35.0, 20.0, 22.0),
        (22.0, 20.0, 26.0),
        (22.0, 20.5, 47.0),
        (47.0, 44.0, 52.0),
        (22.0, 21.9, 35.0),
        (22.0, 20.0, 22.0),
    ] {
        let b = shouldered((top, 10.0), between, (bottom, 10.0));
        let text = line(&b, &six()).expect("the hint");
        assert!(text.contains("nothing between them"), "{between}: {text}");
    }
    // A hole between them that is wider than the far seat is no shoulder.
    let b = shouldered((22.0, 10.0), 24.0, (35.0, 10.0));
    let text = line(&b, &six()).expect("the hint");
    assert!(text.contains("Bore both in the bottom setup"), "{text}");
    // The plan of the rating comes to the same.
    let b = shouldered((22.0, 10.0), 20.0, (35.0, 10.0));
    let a = analyze("part", &b, &six()).expect("analyze");
    let told: Vec<&hints::Hint> = a.setup_hints.iter().flatten().collect();
    let told: Vec<&&hints::Hint> = told.iter().filter(|h| h.id == "one_line").collect();
    assert_eq!(told.len(), 1, "{:?}", a.setup_directions);
    assert!(told[0].text.contains("nothing between them"), "{told:?}");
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

#[test]
fn a_setup_is_named_only_when_the_far_bore_is_the_narrowest() {
    let seats = [16.0, 22.0, 26.0, 35.0, 47.0, 52.0];
    for top in seats {
        for bottom in seats {
            for less in [0.05, 0.5, 1.0, 2.0, 5.0, -3.0] {
                let between = f64::min(top, bottom) - less;
                let b = shouldered((top, 10.0), between, (bottom, 7.0));
                let want = match less > 0.0 {
                    true => "nothing between them",
                    false if bottom <= top && between <= top => "in the top setup",
                    false if top <= bottom && between <= bottom => "in the bottom setup",
                    // Wider than both: a groove, and a tool goes through it.
                    false => "Bore both in the",
                };
                for deg in [0.0, 33.0] {
                    let text = line(&turned::turn(&b, deg), &six()).expect("the hint");
                    assert!(
                        text.contains(want),
                        "{top} {between} {bottom} {deg}: {text}"
                    );
                }
            }
        }
    }
}
