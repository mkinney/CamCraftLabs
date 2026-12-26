//! The answer, the order of the steps and their rows (CamCraftLabs#1386). The thin box is the test
//! of the order: its wall comes first, then the draft, then the corners.

use plugin_panel::steps::{
    Answer, INDENTED, Rank, answer, answer_rows, order, step_rows, waits_for,
};
use plugin_panel::{Cell, WIDTH};

fn rank(rule: &str, to_fix: bool, button: bool, points: f64) -> Rank<'_> {
    Rank {
        rule,
        to_fix,
        button,
        points,
    }
}

fn names<'a>(steps: &[Rank<'a>], pairs: &[(&str, &str)]) -> Vec<&'a str> {
    order(steps, pairs)
        .into_iter()
        .map(|i| steps[i].rule)
        .collect()
}

#[test]
fn the_answer_follows_the_worst_problem() {
    assert_eq!(answer(0, 0), Answer::Ready);
    assert_eq!(answer(0, 6), Answer::Costly);
    assert_eq!(answer(2, 6), Answer::NotYet);
    assert_eq!(answer(1, 0), Answer::NotYet);
}

/// The thin box: a thicker wall moves the faces that are drafted, and draft changes the corners
/// that are rounded, so each comes after the one that would undo it. The corners cost the most and
/// have a button, the wall has none: the pairs win over both.
#[test]
fn the_thin_box_goes_wall_draft_corners() {
    let (wall, draft, corner) = ("MOLD-WALL", "MOLD-DRAFT", "MOLD-CORNER");
    let pairs = [(wall, draft), (draft, corner), (wall, corner)];
    let box_steps = [
        rank(corner, true, true, 30.0),
        rank(draft, true, true, 20.0),
        rank(wall, true, false, 10.0),
    ];
    assert_eq!(names(&box_steps, &pairs), [wall, draft, corner]);
    // Also in any other order of the list, and when the wall only costs.
    let mut turned = box_steps;
    turned.reverse();
    turned[0].to_fix = false;
    assert_eq!(names(&turned, &pairs), [wall, draft, corner]);
    // Without the wall the draft is first.
    assert_eq!(names(&box_steps[..2], &pairs), [draft, corner]);
}

#[test]
fn without_a_pair_what_must_be_fixed_and_has_a_button_is_first() {
    let steps = [
        rank("costly", false, true, 50.0),
        rank("by hand", true, false, 40.0),
        rank("small", true, true, 5.0),
        rank("large", true, true, 9.0),
        rank("same", true, true, 5.0),
    ];
    assert_eq!(
        names(&steps, &[]),
        ["large", "small", "same", "by hand", "costly"]
    );
}

#[test]
fn pairs_in_a_circle_still_give_every_step_once() {
    let steps = [
        rank("a", true, true, 1.0),
        rank("b", true, true, 2.0),
        rank("c", true, true, 0.0),
    ];
    let found = names(&steps, &[("a", "b"), ("b", "a"), ("a", "a")]);
    assert_eq!(found, ["c", "b", "a"]);
    assert!(order(&[], &[("a", "b")]).is_empty());
}

#[test]
fn a_long_sentence_goes_on_in_the_next_row() {
    let long =
        "a long sentence about a wall that does not fit in one row of the panel, so it goes on";
    let cells = step_rows(
        "step",
        &[(false, "Step 1 of 8".into()), (true, long.into())],
    );
    let mut rows = Vec::new();
    for (path, cell) in &cells {
        if let (true, Cell::Text(t)) = (path.ends_with("/text"), cell) {
            rows.push(t.as_str());
        }
    }
    assert_eq!(rows[0], "Step 1 of 8");
    assert_eq!(rows[1..].join(" "), long);
    assert!(rows.iter().all(|r| r.chars().count() <= INDENTED));
    assert_eq!(cells[2], ("/step/0/indent".into(), Cell::Integer(0)));
    assert_eq!(cells[5], ("/step/1/indent".into(), Cell::Integer(1)));
    const { assert!(INDENTED < WIDTH) };
}

#[test]
fn the_answer_and_the_counts_are_the_first_rows() {
    let cells = answer_rows("Can't be made yet", "2 to fix, 6 to consider");
    let paths: Vec<&str> = cells.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            "/summary/0/id",
            "/summary/0/text",
            "/summary/1/id",
            "/summary/1/text"
        ]
    );
}

#[test]
fn a_step_waits_for_the_last_step_before_it_that_can_change_it() {
    let pairs = [("wall", "draft"), ("wall", "corner"), ("draft", "corner")];
    let steps = ["wall", "draft", "hole", "corner"];
    let waits = |at| waits_for(&steps, at, &pairs);
    assert_eq!(
        [waits(0), waits(1), waits(2), waits(3)],
        [None, Some(0), None, Some(1)]
    );
    assert_eq!(waits(9), None);
    // Only a step before it counts.
    assert_eq!(waits_for(&["corner", "wall"], 0, &pairs), None);
}
