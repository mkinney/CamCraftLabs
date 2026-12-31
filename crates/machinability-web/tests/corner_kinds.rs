//! "Fix all like this" takes the chosen corner first and only corners of its kind: between two flat
//! walls, beside a round wall, or beside a flat that is too short for the tool (review of
//! CamCraftLabs#1635). Also what a relief says about a round wall, the note of a corner in which the
//! tool leaves little, and the walls of a narrow V.
//! Provenance: our own parts.

mod outline;
#[allow(dead_code)] // the other shapes of the writer
mod stepgen;

use machinability::brep::Brep;
use machinability::fix::{Pick, SHARP_CORNER, targets};
use machinability::relief::{self, Options, Shape};
use machinability::{Analysis, Settings, analyze};
use machinability_web::fix_json;
use machinability_web::step::read;
use outline::steps::{on_round, stepped};
use outline::{Pt, Q, d_shape, lines, plate, rect, ribbed, window};
use serde_json::{Value, json};

fn moved(all: Vec<Pt>, x: f64, y: f64) -> Vec<Pt> {
    let to = |q: Q| [q[0] + x, q[1] + y];
    let one = |q: Pt| Pt {
        p: to(q.p),
        arc: q.arc.map(|(o, left)| (to(o), left)),
    };
    all.into_iter().map(one).collect()
}

fn rated(step: &str, s: &Settings) -> (Brep, Analysis) {
    let b = read(step).expect("the part reads");
    let a = analyze("part.step", &b, s).expect("analysis");
    (b, a)
}

/// Two round windows that a flat closes, two square ones, one of them a deep pocket, and one whose
/// corners have three small flats each.
fn mixed() -> String {
    let small = stepped(
        &[[-10.0, 10.0], [10.0, 10.0], [10.0, -10.0], [-10.0, -10.0]],
        &|_, t| on_round(t, 3, 0.05),
    );
    let openings = [
        (moved(d_shape(12.0, 60.0), -50.0, 25.0), 0.0),
        (moved(d_shape(12.0, 60.0), -50.0, -25.0), 0.0),
        (moved(window(24.0, 24.0), 0.0, 25.0), 30.0),
        (moved(window(24.0, 24.0), 0.0, -25.0), 2.0),
        (moved(small, 45.0, 0.0), 30.0),
    ];
    plate(&rect(140.0, 100.0), &openings, 40.0)
}

/// The kind of a finding by where it is in the part.
fn kind(x: f64) -> &'static str {
    match x {
        x if x < -25.0 => "round",
        x if x < 25.0 => "flat",
        _ => "short",
    }
}

#[test]
fn like_this_takes_the_chosen_corner_first_and_only_its_kind() {
    let (b, a) = rated(&mixed(), &Settings::default());
    let mut seen = std::collections::BTreeMap::new();
    for (i, m) in a.marks.iter().enumerate() {
        if m.rule_id != SHARP_CORNER {
            continue;
        }
        let all = targets(&b, &a, SHARP_CORNER, &Pick::Like(i + 1)).expect("targets");
        assert_eq!(all[0].number, i + 1);
        let of = kind(m.at[0]);
        assert!(all.iter().all(|t| kind(t.at[0]) == of), "{of}: {all:?}");
        let mut numbers: Vec<usize> = all.iter().map(|t| t.number).collect();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), all.len(), "each corner once");
        let same = *seen.entry(of).or_insert(all.len());
        assert_eq!(
            same,
            all.len(),
            "every corner of a kind takes the same ones"
        );
    }
    // The two groups of flat corners differ in their reason, since one pocket is deep.
    assert_eq!(seen["round"], 4);
    assert_eq!(seen["flat"], 8);
    assert!(seen["short"] >= 4);
    let groups = a.groups.iter().filter(|g| g.rule_id == SHARP_CORNER);
    assert!(groups.count() >= 4);
}

fn fix(step: &str, request: Value) -> Value {
    serde_json::from_str(&fix_json("part.step", step, &request.to_string())).expect("JSON answer")
}

#[test]
fn the_page_never_fixes_another_corner_than_the_chosen_one() {
    let step = mixed();
    let (_, a) = rated(&step, &Settings::default());
    let first = |of: &str| {
        let at =
            |m: &machinability::analysis::Mark| m.rule_id == SHARP_CORNER && kind(m.at[0]) == of;
        a.marks.iter().position(at).expect("a corner") + 1
    };
    let like = |of: &str| {
        let request = json!({ "rule": SHARP_CORNER, "like": first(of), "radius": 3.9 });
        fix(&step, request)
    };
    let flat = like("flat");
    assert_eq!(flat["ok"], true, "{}", flat["error"]);
    assert_eq!(flat["outcome"]["corners"], 8);
    let kept = flat["outcome"]["kept"].as_array().expect("kept");
    let still = |of: &str| {
        let at = |k: &&Value| {
            k["rule_id"] == SHARP_CORNER && kind(k["at"][0].as_f64().expect("x")) == of
        };
        kept.iter().filter(at).count()
    };
    assert_eq!([still("round"), still("flat")], [4, 0]);
    assert!(still("short") >= 4);

    let round = like("round");
    assert_eq!(round["ok"], false);
    let why = round["error"].as_str().expect("error");
    assert!(why.contains("not between two plane walls"), "{why}");
    let short = like("short");
    assert_eq!(short["ok"], false);
    assert!(short["error"].as_str().is_some_and(|e| !e.is_empty()));
}

/// A round rib that meets the wall at 90 degrees: the relief is refused for the round wall, not for
/// the angle.
#[test]
fn a_relief_beside_a_round_wall_says_why_not() {
    let s = Settings::default();
    let step = plate(&rect(90.0, 80.0), &[(ribbed(4.0, 90.0), 4.0)], 12.0);
    let (b, a) = rated(&step, &s);
    let beside =
        |m: &machinability::analysis::Mark| m.rule_id == SHARP_CORNER && m.at[0].abs() < 5.0;
    let n = a
        .marks
        .iter()
        .position(beside)
        .expect("a corner at the rib")
        + 1;
    let plan = relief::plan(
        &b,
        &a,
        &Pick::Numbers(vec![n]),
        &Options::new(Shape::Diagonal),
        &s,
    )
    .expect("plan");
    assert!(plan.reliefs.is_empty());
    let why = &plan.left[0].why;
    assert!(why.contains("a wall of this corner is round"), "{why}");
}

/// The note that little is left, and that the angle is our own limit, stands only where it is so.
#[test]
fn a_corner_with_little_left_says_so() {
    let step = plate(&rect(60.0, 50.0), &[(window(30.0, 20.0), 4.0)], 12.0);
    for (r, little) in [(0.2, true), (3.0, false)] {
        let s = Settings {
            tool_min_radius: r,
            ..Settings::default()
        };
        let (_, a) = rated(&step, &s);
        let sharp = a
            .report
            .findings
            .iter()
            .filter(|f| f.rule_id == SHARP_CORNER);
        let texts: Vec<&str> = sharp.map(|f| f.why.text.as_str()).collect();
        assert_eq!(texts.len(), 4);
        for t in texts {
            assert_eq!(t.contains("less than 0.1 mm"), little, "R{r}: {t}");
            assert_eq!(t.contains("our own limit"), little, "R{r}: {t}");
        }
    }
}

/// The upright walls of a V notch are no odd angles, however narrow it is; the side of the tool
/// would cut them.
#[test]
fn the_walls_of_a_narrow_v_are_no_odd_angles() {
    for deg in [5.0_f64, 10.0, 30.0] {
        let half = 12.0 * (deg / 2.0).to_radians().tan();
        let block = lines(&[
            [-30.0, -20.0],
            [30.0, -20.0],
            [30.0, 20.0],
            [half, 20.0],
            [0.0, 8.0],
            [-half, 20.0],
            [-30.0, 20.0],
        ]);
        let (_, a) = rated(&plate(&block, &[], 15.0), &Settings::default());
        let odd = a.marks.iter().filter(|m| m.rule_id == "MACH-ODD-ANGLE");
        assert_eq!(odd.count(), 0, "{deg} degrees");
    }
}
