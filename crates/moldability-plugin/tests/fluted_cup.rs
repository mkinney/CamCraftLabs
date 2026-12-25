//! CamCraftLabs#1163: the flute steps of the fluted cup that are over the tolerance at only some
//! of the 16 flutes are one row of the feature's pattern -- the number of places the step is
//! measured at, and no spacing, as the step is not at every turn -- not a row per copy. At main
//! (c1b087b0) the cup gave 18 MOLD-WALL-UNIFORM rows, nine of them single copies of two or three
//! flute steps. Injection along +Z, the default settings.
//! Provenance: our own test part (data/mold/parts/cup.step), read by the web page's STEP reader as
//! the plugin reads it, and the mold checks at the default settings.

use mold::Settings;
use moldability_plugin::check;

const RULE: &str = "MOLD-WALL-UNIFORM";

/// The 16 flute faces of the cup: F38 to F68, the even ones.
fn flutes() -> Vec<usize> {
    (38..=68).step_by(2).collect()
}

/// The MOLD-WALL-UNIFORM rows of the cup as the plugin gives them: the text and the faces.
fn cup_rows() -> Vec<(String, Vec<usize>)> {
    let path = format!(
        "{}/../../data/mold/parts/cup.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let c = check(&text, &Settings::default(), &["cup".to_string()], &[]).expect("the cup checks");
    c.check
        .report
        .findings
        .iter()
        .zip(&c.check.marks)
        .filter(|(f, _)| f.rule_id == RULE)
        .map(|(f, m)| (f.what.clone(), m.faces.clone()))
        .collect()
}

/// The numbers of a text between the words `from` and `to`, as in "from 9.52 to 8.50 mm within".
fn two(what: &str, from: &str, to: &str) -> (f64, f64) {
    let pair = what.split_once(from).and_then(|(_, rest)| {
        let (a, b) = rest.split_once(to)?.0.split_once(" to ")?;
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    });
    pair.unwrap_or_else(|| panic!("no numbers between {from:?} and {to:?} in {what:?}"))
}

/// The row says that the wall goes from about `thick` to about `thin` mm, a step within `range`.
fn says(what: &str, (thick, thin): (f64, f64), range: (f64, f64)) {
    let near = |a: f64, b: f64| (a - b).abs() <= 0.1;
    let walls = two(what, "the wall goes from", " mm within");
    assert!(near(walls.0, thick) && near(walls.1, thin), "{what}");
    assert_eq!(two(what, "A like step of", " mm is found"), range, "{what}");
    // Each wall is rounded to 0.01 mm in the text, so their difference is off by up to that.
    let change = walls.0 - walls.1;
    let off = 0.01 + 1e-9;
    assert!(range.0 - off <= change && change <= range.1 + off, "{what}");
}

#[test]
fn the_cup_gives_one_row_per_step_not_one_row_per_copy() {
    let rows = cup_rows();
    // The cup gives eleven rows: three that go all the way round or across the part, six flute
    // steps at every turn of the 16 flutes, and two flute steps at only some of the copies.
    assert_eq!(rows.len(), 11, "{rows:#?}");
    // No row is a single copy of a flute step.
    let flutes = flutes();
    let on_flutes: Vec<&(String, Vec<usize>)> = rows
        .iter()
        .filter(|(_, faces)| !faces.is_empty() && faces.iter().all(|f| flutes.contains(f)))
        .collect();
    assert_eq!(on_flutes.len(), 8, "{on_flutes:#?}");
    // Six steps are at every turn: one row each, with the spacing of the 16 flutes.
    let every = on_flutes
        .iter()
        .filter(|(what, faces)| what.contains("16 places, every 22.5 degrees") && faces.len() == 16)
        .count();
    assert_eq!(every, 6, "{on_flutes:#?}");
    // Two steps are over the tolerance at only some of the copies: one row each, the number of
    // the places the step is measured at, and no spacing, as the places need not be evenly spaced.
    let partial: Vec<&(String, Vec<usize>)> = on_flutes
        .iter()
        .copied()
        .filter(|(what, _)| what.contains("places around the pull axis"))
        .collect();
    assert_eq!(partial.len(), 2, "{partial:?}");
    // The row marks the flutes that it counts, and not the ones within the limit.
    let row = |places: usize| {
        let text = format!("found at {places} places");
        let found = partial.iter().find(|(what, _)| what.contains(&text));
        let (what, faces) = found.unwrap_or_else(|| panic!("no {text} in {partial:?}"));
        assert!(!what.contains("every"), "{what}");
        assert_eq!(faces.len(), places, "{what}: {faces:?}");
        (what, faces)
    };
    // The two steps of the issue, with every flute that had a row of its own at c1b087b0.
    let (ten, faces) = row(10);
    says(ten, (9.5, 8.5), (0.96, 1.06));
    assert!([44, 48, 50].iter().all(|f| faces.contains(f)), "{faces:?}");
    let (seven, faces) = row(7);
    says(seven, (8.8, 7.8), (0.85, 0.95));
    let single = [38, 50, 52, 54, 56, 68];
    assert!(single.iter().all(|f| faces.contains(f)), "{faces:?}");
}
