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

/// The change of one row's wall text: "the wall goes from 9.52 to 8.50 mm within 3.00 mm".
fn change(what: &str) -> f64 {
    what.split("within ")
        .nth(1)
        .and_then(|s| s.split(" mm").next())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("no change in {what:?}"))
}

#[test]
fn the_cup_gives_one_row_per_step_not_one_row_per_copy() {
    let rows = cup_rows();
    // The cup gives eleven rows: three that go all the way round or across the part, six flute
    // steps at every turn of the 16 flutes, and two flute steps at only some of the copies.
    assert_eq!(rows.len(), 11, "{rows:#?}");
    // No row is a single copy of a flute step: every row that stands on the flutes names all 16
    // of them, as a row of a feature names all the faces of the feature.
    let flutes = flutes();
    let on_flutes: Vec<&(String, Vec<usize>)> = rows
        .iter()
        .filter(|(_, faces)| !faces.is_empty() && faces.iter().all(|f| flutes.contains(f)))
        .collect();
    assert_eq!(on_flutes.len(), 8, "{on_flutes:#?}");
    assert!(
        on_flutes.iter().all(|(_, faces)| faces.len() == 16),
        "{on_flutes:#?}"
    );
    // Six steps are at every turn: one row each, with the spacing of the 16 flutes.
    let every = on_flutes
        .iter()
        .filter(|(what, _)| what.contains("16 places, every 22.5 degrees"))
        .count();
    assert_eq!(every, 6, "{on_flutes:#?}");
    // Two steps are over the tolerance at only some of the copies: one row each, the number of
    // the places the step is measured at, and no spacing, as the places need not be evenly spaced.
    let partial: Vec<&str> = on_flutes
        .iter()
        .map(|(what, _)| what.as_str())
        .filter(|what| what.contains("places around the pull axis"))
        .collect();
    assert_eq!(partial.len(), 2, "{partial:?}");
    for what in &partial {
        assert!(!what.contains("every"), "{what}");
    }
    let ten = partial
        .iter()
        .find(|what| what.contains("found at 10 places"))
        .unwrap_or_else(|| panic!("no row of 10 places in {partial:?}"));
    let seven = partial
        .iter()
        .find(|what| what.contains("found at 7 places"))
        .unwrap_or_else(|| panic!("no row of 7 places in {partial:?}"));
    // The readings of the issue are real: the wall goes from about 9.5 to 8.5 mm at the lower
    // band and from about 8.8 to 7.8 mm at the upper one (the issue's run at c1b087b0 gave
    // 1.99 mm and 1.88 mm within; the numbers below are this main's reader).
    assert!((2.5..3.5).contains(&change(ten)), "{ten}");
    assert!((1.5..2.5).contains(&change(seven)), "{seven}");
}
