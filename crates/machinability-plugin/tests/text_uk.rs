//! The Ukrainian texts of the panel (locales/uk/; CamCraftLabs#1106): the text that a count shows,
//! and one word for one thing with the findings. The checks that hold for every language are in
//! tests/translations.rs. Provenance: our own tests, after the reads for CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tn};

#[test]
fn a_count_shows_the_text_of_its_form() {
    let places = ("row.places.one", "row.places.other");
    let of = |n: usize| with_language("uk", || tn(places, n, &[]));
    for (n, word) in [
        (0, "місць"),
        (1, "місце"),
        (2, "місця"),
        (4, "місця"),
        (5, "місць"),
        (12, "місць"),
        (21, "місце"),
        (22, "місця"),
        (101, "місце"),
    ] {
        assert_eq!(of(n), format!("{n} {word}"));
    }
}

/// The status of a fix that left corners: the verb agrees with the corners that are left.
#[test]
fn a_fix_that_left_corners_is_a_sentence() {
    let forms = ("fix.rounded_some.one", "fix.rounded_some.other");
    let of = |left: usize| {
        let all = 8 + left;
        let args: [(&str, &dyn std::fmt::Display); 5] = [
            ("corners", &8),
            ("all", &all),
            ("radius", &"3.9"),
            ("left", &"X"),
            ("score", &"S"),
        ];
        with_language("uk", || tn(forms, left, &args))
    };
    for (left, verb) in [
        (1, "лишився"),
        (2, "лишилися"),
        (5, "лишилися"),
        (21, "лишився"),
        (22, "лишилися"),
    ] {
        let all = 8 + left;
        let want = format!("Заокруглено кутів: 8 з {all}, радіус R3.9; X, {verb} без змін. S");
        assert_eq!(of(left), want);
    }
}

/// The soft jaws that are drawn are blanks: the shop mills the shape of the part into them.
#[test]
fn drawn_soft_jaws_are_blanks() {
    let text = CATALOGS.own("uk", "status.jaws.soft").unwrap_or_default();
    assert!(text.contains("заготовки, які майстерня фрезерує"), "{text}");
}

/// The help of the machine field names the mark as the list of the machines shows it.
#[test]
fn the_mark_of_a_machine_is_quoted_as_it_is_shown() {
    let of = |id| CATALOGS.own("uk", id).unwrap_or_default();
    let mark = of("choice.travel.specs").trim_start_matches("{machine}, ");
    assert!(!mark.is_empty() && of("field.machine.help").contains(mark));
}

#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, _) in CATALOGS.english {
        let text = CATALOGS.own("uk", id).unwrap_or_default().to_lowercase();
        for wrong in [
            "установка",
            "установки",
            "карман",
            "папк",
            "проект",
            "ы",
            "э",
            "ё",
        ] {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
    }
}
