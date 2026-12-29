//! The Russian texts of the panel (locales/ru/; CamCraftLabs#1106): the text that a count shows,
//! lists, and one word for one thing with the findings. The checks that hold for every language are
//! in tests/translations.rs. Provenance: our own tests, after the review of CamCraftLabs#1181.

use machinability::text::with_language;
use machinability_plugin::text::{CATALOGS, tlist, tn};

const PLACES: (&str, &str) = ("row.places.one", "row.places.other");

#[test]
fn a_count_shows_the_text_of_its_form() {
    let of = |n: usize| with_language("ru", || tn(PLACES, n, &[]));
    for (n, word) in [
        (1, "место"),
        (2, "места"),
        (5, "мест"),
        (11, "мест"),
        (21, "место"),
        (22, "места"),
        (101, "место"),
        (111, "мест"),
    ] {
        assert_eq!(of(n), format!("{n} {word}"));
    }
    assert_eq!(tn(PLACES, 21, &[]), "21 places");
    assert_eq!(with_language("de", || tn(PLACES, 21, &[])), "21 Stellen");
}

/// 21 findings named one by one are plural, though the number 21 takes the form of one.
#[test]
fn a_list_of_21_findings_is_plural() {
    let forms = ("corner.solidcraft.one", "corner.solidcraft.other");
    let of = |n: usize| with_language("ru", || tlist(forms, n, &[("list", &"3, 4")]));
    assert!(of(1).ends_with("для 1 (замечание 3, 4)"), "{}", of(1));
    assert!(of(2).ends_with("для 2 (замечания 3, 4)"), "{}", of(2));
    assert!(of(21).ends_with("для 21 (замечания 3, 4)"), "{}", of(21));
}

/// The status of a fix that left corners: no participle has to agree with a number.
#[test]
fn a_fix_that_left_corners_is_a_sentence() {
    let forms = ("fix.rounded_some.one", "fix.rounded_some.other");
    let of = |left: usize| {
        with_language("ru", || {
            tn(
                forms,
                left,
                &[
                    ("corners", &8),
                    ("all", &(8 + left)),
                    ("radius", &"3.9"),
                    ("left", &"X"),
                    ("score", &"S"),
                ],
            )
        })
    };
    for left in [2, 5, 11] {
        let want = format!(
            "Скруглено углов: 8 из {}, радиус R3.9; X, оставлены как были. S",
            8 + left
        );
        assert_eq!(of(left), want);
    }
    assert!(of(1).contains("X, оставлен как был."), "{}", of(1));
}

/// "within {distance} mm" is a limit, not a distance; the fix takes a floor at 3 mm too.
#[test]
fn a_text_keeps_its_limit() {
    for (id, limit) in [
        ("error.none_near", "в пределах {distance} mm"),
        ("entry.fix-through.text", "не более 3 mm"),
    ] {
        let text = CATALOGS.own("ru", id).unwrap_or_default();
        assert!(text.contains(limit), "{id}: {text}");
    }
}

#[test]
fn one_thing_has_one_name_in_the_panel() {
    for (id, text) in CATALOGS.english.iter().filter_map(|(id, _)| {
        let own = CATALOGS.own("ru", id);
        own.map(|text| (id, text.to_lowercase()))
    }) {
        for wrong in ["находк", "находок", "вкладк", "свойств", "чертёж", "чертеж"]
        {
            assert!(!text.contains(wrong), "{id}: {wrong}: {text}");
        }
        let words = text.split(|c: char| !c.is_alphanumeric());
        for word in words {
            assert!(
                !["фрезер", "фрезера", "резец"].contains(&word),
                "{id}: {text}"
            );
        }
    }
    let faces = CATALOGS.own("ru", "status.no_faces").unwrap_or_default();
    assert!(faces.ends_with("её места их называют."), "{faces}");
}
