//! The answer for a silicone mold with the master on the board and held off it (CamCraftLabs#961):
//! a pocket that is wider inside than its mouth never gets "Ready to make" or "Can be made, but
//! costly", whatever way it faces; a straight pocket that faces down keeps its answer.
//! Provenance: our own tests on our own parts (the mold crate's cut box).

use machinability::brep::Brep;
use moldability_plugin::options::settings;
use moldability_plugin::page::html;
use moldability_plugin::{Checked, check_read};
use serde_json::{Value, json};

#[path = "../../mold/tests/support/cut_box.rs"]
mod cut_box;
use cut_box::cut_box;

const COSTLY: &str = "Can be made, but costly";
const OPEN: &str = "Not ready: check incomplete";
const HELD: &str = "is not measured in a hole, a pocket or a hollow";
const BOARD: &str = "The board closes";

/// 60 x 60 x 40 mm with a pocket from below: a mouth of 20 x 20 mm, 10 mm deep, and behind it 40 x
/// 40 mm, 15 mm high. With `vent`, a hole of 2 x 2 mm goes through the roof of the pocket.
fn narrow_mouth(vent: bool) -> Brep {
    let mut cuts = vec![
        ([20.0, 20.0, 0.0], [40.0, 40.0, 10.0]),
        ([10.0, 10.0, 10.0], [50.0, 50.0, 25.0]),
    ];
    if vent {
        cuts.push(([29.0, 29.0, 25.0], [31.0, 31.0, 40.0]));
    }
    cut_box([60.0, 60.0, 40.0], &cuts)
}

fn straight() -> Brep {
    cut_box(
        [60.0, 60.0, 40.0],
        &[([10.0, 10.0, 0.0], [50.0, 50.0, 25.0])],
    )
}

/// The part turned so that its +Z is the axis `k`, or the other way along it with `over`.
fn turned(mut part: Brep, k: usize, over: bool) -> Brep {
    for p in part.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        // Half a turn round X, then the axes one place on: both keep the outside out.
        if over {
            *p = [p[0], -p[1], -p[2]];
        }
        let from = *p;
        for (i, x) in from.into_iter().enumerate() {
            p[(i + k + 1) % 3] = x;
        }
    }
    part
}

fn vacuum(mut values: Value) -> Value {
    values["vacuum"] = json!(5);
    values["vacuum_time"] = json!(5);
    values["vacuum_in_box"] = json!(true);
    values
}

fn checked(part: Brep, pull: &str, off_board: bool, with_vacuum: bool) -> Checked {
    let mut values = json!({"process": "resin-silicone", "silicone": "smooth-sil-940", "pull": pull, "off_board": off_board});
    if with_vacuum {
        values = vacuum(values);
    }
    let s = settings(&values).expect("settings");
    check_read(part, &s, &[], (&["Part".to_string()], &[]), &[], None).expect("a check")
}

/// What is wrong with the answer of `c`, when it is not `answer` with the sentence `why` only.
fn wrong(name: &str, c: &Checked, answer: &str, why: Option<&str>) -> Option<String> {
    let (open, top) = (&c.panel.steps.open, &c.panel.steps.top()[0]);
    let page = html(c);
    let said = match why {
        Some(w) => open.len() == 1 && open[0].contains(w) && page.contains(w),
        None => open.is_empty(),
    };
    let good = top == answer && said && page.contains(answer);
    (!good).then(|| format!("{name}: {top:?} for {answer:?}, open: {open:?}"))
}

const PULLS: [&str; 6] = ["+x", "-x", "+y", "-y", "+z", "-z"];

/// The same block in the four ways of the review of this check.
#[test]
fn a_pocket_wider_than_its_mouth_is_open_on_the_board_and_off_it() {
    let rows = [
        ("off the board, vacuum", false, "+z", true, true, HELD),
        ("off the board, no vacuum", false, "+z", true, false, HELD),
        ("off the board, vent", true, "+z", true, false, HELD),
        ("turned over, off the board", false, "-z", true, true, HELD),
        ("on the board", false, "+z", false, true, BOARD),
    ];
    let bad: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, vent, pull, off, with_vacuum, why)| {
            let c = checked(narrow_mouth(vent), pull, off, with_vacuum);
            wrong(name, &c, OPEN, Some(why))
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The block as it stands, pulled each of the six ways, and then turned with its pull, so that its
/// pocket faces down each time.
#[test]
fn the_answer_is_open_whatever_way_the_pocket_faces() {
    let mut bad: Vec<String> = Vec::new();
    for (i, pull) in PULLS.into_iter().enumerate() {
        for off in [true, false] {
            let c = checked(narrow_mouth(false), pull, off, true);
            let why = if pull == "+z" && !off { BOARD } else { HELD };
            bad.extend(wrong(&format!("{pull}, off {off}"), &c, OPEN, Some(why)));
            let part = turned(narrow_mouth(false), i / 2, i % 2 == 1);
            let c = checked(part, pull, off, true);
            let why = if off { HELD } else { BOARD };
            let name = format!("{pull} with the part, off {off}");
            bad.extend(wrong(&name, &c, OPEN, Some(why)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Silicone in a straight pocket that faces down leaves it without a stretch: its air is the only
/// finding. On the board the mold does not form it.
#[test]
fn a_straight_pocket_that_faces_down_keeps_its_answer() {
    let mut bad: Vec<String> = Vec::new();
    for (i, pull) in PULLS.into_iter().enumerate() {
        let part = || turned(straight(), i / 2, i % 2 == 1);
        for with_vacuum in [true, false] {
            let c = checked(part(), pull, true, with_vacuum);
            let name = format!("{pull}, vacuum {with_vacuum}");
            bad.extend(wrong(&name, &c, COSTLY, None));
        }
        let c = checked(part(), pull, false, true);
        bad.extend(wrong(
            &format!("{pull}, on the board"),
            &c,
            OPEN,
            Some(BOARD),
        ));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
