//! A part with a hole that was not judged is not "Ready to make" (CamCraftLabs#1617): the finding is a
//! note with no points, so the counts alone would say that nothing is left to do.
//! Provenance: our own tests on our own part.

#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::placed::Part;
use machinability_plugin::steps::{lines, top};
use machinability_plugin::{Rated, rate_part};
use machinability_web::step;
use stepgen::coarse::{coarse, text};

fn rate(corners: &[f64]) -> Rated {
    let plate = step::read(&text(&[])).expect("the plate");
    let part = Part::still(coarse(plate, corners));
    rate_part(part, &Settings::default(), &["Part".into()], &[], None).expect("a rating")
}

/// The rim with corners at 0, 100 and 200 degrees says nothing; the one of six flats is judged.
#[test]
fn a_hole_that_was_not_judged_is_not_ready() {
    let r = rate(&[0.0, 100.0, 200.0]);
    assert_eq!(
        top(&r.model),
        ["Not ready: check incomplete", "The tab Fix says why."]
    );
    let steps = r.model.steps.as_ref().expect("the steps");
    let said = "The hole D5.00 was not judged: an edge of it is too coarse in the mesh.";
    assert_eq!(steps.open, [said]);
    let fix = lines(steps, 1);
    assert!(fix.iter().any(|(_, l)| l == said), "{fix:?}");
    assert!(!fix.iter().any(|(_, l)| l.contains("Make it")), "{fix:?}");

    let r = rate(&[0.0, 60.0, 120.0, 180.0, 240.0, 300.0]);
    assert_eq!(top(&r.model), ["Ready to make", "Nothing to fix"]);
}

/// The sentence has no title before it, in a language with its own space before a colon too.
#[test]
fn the_sentence_in_other_languages() {
    for (tag, said) in [
        ("fr", "Le trou D5.00 n'a pas été évalué : un"),
        ("de", "Die Bohrung D5.00 wurde nicht beurteilt: eine"),
        ("ja", "穴 D5.00 は判定していません: "),
    ] {
        let open = with_language(tag, || {
            let r = rate(&[0.0, 100.0, 200.0]);
            r.model.steps.expect("the steps").open
        });
        assert_eq!(open.len(), 1, "{tag}: {open:?}");
        let line = open[0].replace("5,00", "5.00");
        assert!(line.starts_with(said), "{tag}: {line}");
    }
}
