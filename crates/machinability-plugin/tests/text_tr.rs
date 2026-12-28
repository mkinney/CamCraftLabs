//! The Turkish texts of the panel (locales/tr/; CamCraftLabs#1106): a count, a list, one word for one
//! thing with the findings, and a requirement whose rule has a title that starts with İ. The checks
//! that hold for every language are in tests/translations.rs.
//! Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::rate;
use machinability_plugin::requirement::{Verdict, judge};
use machinability_plugin::text::{CATALOGS, tlist, tn};

/// The noun is singular after every number, and the list of finding numbers is not.
#[test]
fn a_count_and_a_list_show_the_text_of_their_form() {
    let places = ("row.places.one", "row.places.other");
    for n in [0, 1, 2, 21] {
        let text = with_language("tr", || tn(places, n, &[]));
        assert_eq!(text, format!("{n} yer"));
    }
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("tr", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("(bulgu: 3, 4)"), "{}", of(1));
    assert!(of(2).ends_with("(bulgular: 3, 4)"), "{}", of(2));
}

/// The rule of a requirement is found among the checks that ran by its title in small letters: the
/// title `İnce duvar` and the check `ince duvar` must become the same text.
#[test]
fn a_requirement_finds_a_rule_whose_title_starts_with_a_dotted_i() {
    let path = format!(
        "{}/../../data/machinability/solidcraft/thin_wall.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).expect("part");
    let verdict = |language: &str| {
        with_language(language, || {
            let rated = rate(&step, &Settings::default(), &["Body1".into()], &[]).expect("rate");
            judge("no MACH-THIN-WALL no MACH-SMALL-RADIUS", &rated.analysis).verdict
        })
    };
    assert_ne!(verdict("en"), Verdict::NeedsReview);
    assert_eq!(verdict("tr"), verdict("en"));
}

#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("tr", id).unwrap_or_default().to_lowercase();
        for wrong in ["radyüs", " alet", "makine", "cidar", "imbus"] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
    let own = |id| CATALOGS.own("tr", id).unwrap_or_default();
    assert!(own("status.threads.nothing").contains("kılavuz altı deliği"));
}
