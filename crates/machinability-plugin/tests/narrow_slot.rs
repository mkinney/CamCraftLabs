//! A fix of a whole row where some corners cannot take the radius (CamCraftLabs#461), natively:
//! the demo part's T-slot is 6 mm wide at its corners, so R3.9 (the default) fits at neither end,
//! while the wall faces there are 14 mm wide at the undercut below. The same clicks run through
//! SolidCraft in CI (sequence-tests/narrow-slot-row.json).

use machinability::Settings;
use machinability::fix::{Outcome, Pick, Target};
use machinability_plugin::partial::{self, TRIES};
use machinability_plugin::{fix, panel};
use serde_json::json;

fn part(name: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn demo() -> String {
    part("machinability_demo")
}

fn in_slot(t: &Target) -> bool {
    t.at[0] > -1.0 && t.at[0] < 31.0 && t.at[1] < -16.0
}

#[test]
fn the_width_is_measured_at_the_corner_not_over_the_merged_wall() {
    let s = Settings::default();
    let all = fix::plan(&demo(), &s, &Pick::All, 3.9).unwrap();
    assert_eq!(all.targets.len(), 12);
    let blocked = fix::room(&all.brep, &all.targets, 3.9);
    let slot: Vec<usize> = all
        .targets
        .iter()
        .filter(|t| in_slot(t))
        .map(|t| t.number)
        .collect();
    assert_eq!(slot.len(), 4);
    assert_eq!(blocked.iter().map(|b| b.number).collect::<Vec<_>>(), slot);
    for b in &blocked {
        assert!(
            b.why.contains(
                "6.00 mm wide and the 2 fillets of R3.9 at its ends need 7.80 mm; R3 or less fits"
            ),
            "{b:?}"
        );
    }
    // R3 fits (the issue: SolidCraft builds it), and one corner alone may use the whole wall.
    assert_eq!(fix::room(&all.brep, &all.targets, 3.0), vec![]);
    for n in slot {
        let one = fix::plan(&demo(), &s, &Pick::Numbers(vec![n]), 3.9).unwrap();
        assert_eq!(fix::room(&one.brep, &one.targets, 3.9), vec![]);
    }
}

/// The floor or the top edge of a wall may slope: it starts at the corner, so it crosses the
/// heights the wall is measured at close to it, but the wall does not end there. The 20 mm square
/// pocket of sharp_corner (floor at z 12, top at z 20), with one of the two tilted by 4 mm along X.
#[test]
fn a_sloped_floor_or_top_edge_is_not_the_end_of_the_wall() {
    let flat = fix::plan(&part("sharp_corner"), &Settings::default(), &Pick::All, 3.9).unwrap();
    assert_eq!(flat.targets.len(), 4);
    let x0 = flat
        .targets
        .iter()
        .map(|t| t.at[0])
        .fold(f64::MAX, f64::min);
    for level in [12.0, 20.0] {
        let tilt = |v: &mut [f64; 3]| {
            if (v[2] - level).abs() < 1e-6 {
                v[2] += 4.0 * (v[0] - x0) / 20.0;
            }
        };
        let (mut brep, mut targets) = (flat.brep.clone(), flat.targets.clone());
        brep.faces
            .iter_mut()
            .flat_map(|f| &mut f.vertices)
            .for_each(tilt);
        for e in brep.edges.iter_mut().filter(|e| e.line) {
            let old = e.mid;
            tilt(&mut e.a);
            tilt(&mut e.b);
            e.mid = [0, 1, 2].map(|i| (e.a[i] + e.b[i]) / 2.0);
            for t in targets.iter_mut().filter(|t| t.at == old) {
                t.at = e.mid;
            }
        }
        let moved = targets.iter().zip(&flat.targets);
        let moved = moved.filter(|(a, b)| a.at != b.at).count();
        assert_eq!(moved, 2, "z {level}: the corners at the far end move");
        assert_eq!(fix::room(&brep, &targets, 3.9), vec![], "z {level}");
        // The walls are still measured: 20 mm wide, with a corner at each end.
        let blocked = fix::room(&brep, &targets, 12.0);
        assert_eq!(blocked.len(), 4, "z {level}");
        for b in &blocked {
            assert!(
                b.why
                    .contains("20.00 mm wide and the 2 fillets of R12 at its ends need 24.00 mm"),
                "z {level}: {b:?}"
            );
        }
    }
}

fn outcome(corners: usize) -> Outcome {
    Outcome {
        rule: "MACH-SHARP-CORNER".into(),
        radius: 3.9,
        corners,
        score_before: 31.0,
        score_after: 45.0,
        verdict_after: String::new(),
        volume_before: 0.0,
        volume_after: 0.0,
        volume_expected: 0.0,
        gone: vec![],
        kept: vec![],
        new: vec![],
    }
}

#[test]
fn the_panel_says_what_was_rounded_and_what_was_left() {
    let all = fix::plan(&demo(), &Settings::default(), &Pick::All, 3.9).unwrap();
    let left = fix::room(&all.brep, &all.targets, 3.9);
    let text = partial::status(&outcome(8), &left);
    assert_eq!(
        text,
        "Rounded 8 of 12 corners with R3.9; 4 at 6 mm wide walls need R3 or less, kept as they were. Score 31 → 45. Undo to go back."
    );
    // All of it shows: the panel has three status rows.
    assert_eq!(panel::wrap(&text, panel::WIDTH).join(" "), text);
    let reply = partial::reply(&outcome(8), &left);
    assert_eq!(reply["applied"], true);
    assert_eq!(
        (&reply["corners"], &reply["chosen"]),
        (&json!(8), &json!(12))
    );
    assert_eq!(reply["refused"].as_array().map(Vec::len), Some(4));
    assert_eq!(reply["refused"][0]["finding"], left[0].number);
    assert_eq!(reply["status"], text);
    // One corner reads as one, and a fix that left none reads as before.
    assert!(partial::status(&outcome(8), &left[..1]).contains(
        "8 of 9 corners with R3.9; 1 at a 6 mm wide wall needs R3 or less, kept as it was."
    ),);
    assert_eq!(partial::status(&outcome(8), &[]), fix::status(&outcome(8)));
}

/// R3, the radius the message gives, in the 6 mm slot: a corner across the slot that
/// only the rating after the fix lists is a new finding, not the rounded corner still there.
#[test]
fn a_corner_across_the_slot_is_not_the_rounded_one() {
    let all = fix::plan(&demo(), &Settings::default(), &Pick::All, 3.0).unwrap();
    let t = all.targets.iter().find(|t| t.at == [0.0, -23.0, 25.0]);
    let t = t.expect("the slot's corner").clone();
    let mut after = all.before.clone();
    after.marks[t.number - 1].at = [0.0, -17.0, 25.0];
    let o = machinability::fix::compare(&all.before, &after, &[t], 3.0);
    assert_eq!((o.gone.len(), o.new.len()), (1, 1));
    assert_eq!(o.new[0].at, [0.0, -17.0, 25.0]);
}

/// SolidCraft answers a `timeline.add` fillet it cannot build with an `error` in the reply.
#[test]
fn a_test_fillet_is_solidcrafts_fillet_feature_and_its_reply_is_read() {
    let test = partial::test_feature(&corners(2), 3.9, "Part");
    assert_eq!(test["feature"]["body"], "Part");
    assert_eq!(test["feature"]["type"], "fillet");
    assert_eq!(test["feature"]["radius"], "3.9mm");
    assert_eq!(
        test["feature"]["edges"],
        json!([[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]])
    );
    assert_eq!(partial::failed(&json!({"feature": 21})), None);
    assert_eq!(
        partial::failed(&json!({"feature": 21, "error": null})),
        None
    );
    let failed = json!({"feature": 21, "error": "the radius is too large"});
    assert_eq!(
        partial::failed(&failed).as_deref(),
        Some("the radius is too large")
    );
    let later = json!({"feature": 21, "failing": [{"feature": "Hole", "error": "x"}]});
    assert!(partial::failed(&later).is_some_and(|e| e.contains("Hole")));
}

fn corners(n: usize) -> Vec<Target> {
    (1..=n)
        .map(|number| Target {
            number,
            at: [number as f64, 0.0, 0.0],
            faces: vec![],
            length: 1.0,
            angle: std::f64::consts::FRAC_PI_2,
            round: None,
        })
        .collect()
}

/// Runs `most` against a stand-in for SolidCraft that refuses the sets `bad` names. Returns the
/// rounded and refused numbers, the corners of the last test that was built, and the tries.
fn run(
    n: usize,
    tries: usize,
    bad: impl Fn(&[usize]) -> Option<String>,
) -> (Vec<usize>, Vec<usize>, Vec<usize>, usize) {
    let (mut built, mut count) = (Vec::new(), 0);
    let (kept, refused) = partial::most(&corners(n), tries, |set| {
        count += 1;
        let mut numbers: Vec<usize> = set.iter().map(|t| t.number).collect();
        numbers.sort_unstable();
        let why = bad(&numbers);
        if why.is_none() {
            built = numbers;
        }
        Ok::<_, ()>(why)
    })
    .unwrap();
    (
        kept.iter().map(|t| t.number).collect(),
        refused.iter().map(|b| b.number).collect(),
        built,
        count,
    )
}

#[test]
fn the_corners_solidcraft_refuses_are_found_and_the_rest_are_rounded() {
    // None refused: one test.
    assert_eq!(
        run(5, TRIES, |_| None),
        (vec![1, 2, 3, 4, 5], vec![], vec![1, 2, 3, 4, 5], 1)
    );
    // One of 72, unnamed, within the tries; the others were built together in a test.
    let one = |s: &[usize]| s.contains(&40).then(|| "no".to_string());
    let (kept, refused, built, tries) = run(72, TRIES, one);
    assert_eq!((kept.len(), refused), (71, vec![40]));
    assert_eq!(built, kept);
    assert!(tries <= 16, "{tries}");
    // Named by its point: no search.
    let named = |s: &[usize]| {
        s.contains(&9)
            .then(|| "edge at [9, 0, 0] fails".to_string())
    };
    assert_eq!(run(72, TRIES, named).3, 3);
    // Two that fit alone but not together: one of them is rounded.
    let pair = |s: &[usize]| (s.contains(&1) && s.contains(&2)).then(|| "no".to_string());
    assert_eq!(run(2, TRIES, pair), (vec![1], vec![2], vec![1], 3));
    // One that is built alone but with no other corner: it is left, not the seven others.
    let spoils = |s: &[usize]| (s.contains(&1) && s.len() > 1).then(|| "no".to_string());
    let (kept, refused, built, _) = run(8, TRIES, spoils);
    assert_eq!((&kept, refused), (&vec![2, 3, 4, 5, 6, 7, 8], vec![1]));
    assert_eq!(built, kept);
}

#[test]
fn a_fix_that_solidcraft_refuses_whole_stops_and_changes_nothing() {
    let (kept, refused, built, tries) = run(72, TRIES, |_| Some("no".into()));
    assert_eq!((kept.len(), refused.len(), built.len()), (0, 72, 0));
    assert_eq!(tries, TRIES - 1);
    let gone = partial::most(&corners(3), TRIES, |_| Err::<Option<String>, _>("stopped"));
    assert_eq!(gone.unwrap_err(), "stopped");
}

/// CamCraftLabs#1446: for a part in a moved component the tested feature is also the fix.
#[test]
fn the_tested_fillet_is_the_one_that_is_made() {
    let made = partial::feature(&corners(2), 3.9, "Part");
    let test = partial::test_feature(&corners(2), 3.9, "Part");
    assert_eq!(test["feature"]["edges"], made["feature"]["edges"]);
    assert_eq!(made["feature"]["body"], "Part");
    // The test has a name that says what it is; the fix gets SolidCraft's own.
    assert!(test["feature"]["name"].is_string() && made["feature"].get("name").is_none());
}
