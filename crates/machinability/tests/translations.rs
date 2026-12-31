//! The translated catalogs (locales/, CamCraftLabs#1106): each has every text of the code and of
//! the data files and no other, with the placeholders, numbers, units and codes of the English.
//! Provenance: our own tests.

mod data_ids;
#[path = "../../findings/tests/translation_check/mod.rs"]
mod translation_check;

use findings::catalog::{Catalogs, Entries, Texts};
use machinability::text::{CATALOGS, language, tf, with_language};
use std::path::Path;
use translation_check::{catalog_errors, errors, file_errors};

#[test]
fn each_language_has_every_text_with_its_numbers_and_codes() {
    let found = catalog_errors(&CATALOGS, &data_ids::all());
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn each_locale_file_says_whether_a_native_speaker_reviewed_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let (tags, found) = file_errors(&dir);
    assert!(found.is_empty(), "{}", found.join("\n"));
    let listed: Vec<&str> = CATALOGS.others.iter().map(|(tag, _)| *tag).collect();
    assert_eq!(tags.iter().map(String::as_str).collect::<Vec<_>>(), listed);
    for tag in [
        "ar", "bg", "cs", "da", "de", "es", "fi", "fr", "hi", "hu", "it", "ja", "ko", "nl", "no",
        "pl", "pt", "ro", "ru", "sv", "tr", "uk", "zh-cn",
    ] {
        assert!(tags.contains(tag), "no {tag} in {tags:?}");
    }
}

/// The check finds each kind of fault that a translation may bring in, and no fault in a good one.
#[test]
fn a_changed_number_unit_code_or_placeholder_is_found() {
    let en = "MACH-FINISH: hole D{d} is {depth} mm deep, {k} x its diameter; take M6 or 1/4, 0.5 mm \
              at -5, and type `no costly`.";
    let good = "MACH-FINISH: Bohrung D{d} ist {depth} mm tief, {k} x ihr Durchmesser; M6 oder 1/4 \
                nehmen, 0.5 mm bei -5, und `no costly` eingeben.";
    assert_eq!(errors(en, good), Vec::<String>::new());
    // Chinese and Japanese have no spaces around a value.
    assert!(errors("wall {t} mm thick", "壁厚{t} mm").is_empty());
    assert!(errors("{t} mm thick", "{t} mm厚").is_empty());
    assert!(errors("over {k} x the depth", "深度的 {k} 倍以上").is_empty());
    assert!(errors("over 3 times the depth", "深度的 3 倍以上").is_empty());
    assert!(errors("over 3 diameters", "超过 3 倍直径").is_empty());
    assert!(!errors("over {k} the depth", "深度的 {k} 倍以上").is_empty());
    // A word that starts with the letter of a unit is no unit.
    assert!(errors("and {n} more", "y {n} más").is_empty());
    assert!(!errors("and {n} more", "y {n} m").is_empty());
    for (from, to) in [
        ("{depth} mm", "{depth} cm"),
        ("{depth} mm", "{depth}"),
        ("{depth}", "{Tiefe}"),
        ("D{d}", "R{d}"),
        ("{k} x", "{k}"),
        ("M6", "M8"),
        ("1/4", "1/2"),
        ("0.5 mm", "0,5 mm"),
        ("0.5 mm", "0.5 µm"),
        ("-5", "5"),
        ("`no costly`", "`nichts Kostspieliges`"),
        ("MACH-FINISH", "MACH-FERTIG"),
        ("Bohrung", "Bohrung 2"),
    ] {
        let bad = good.replace(from, to);
        assert_ne!(bad, good, "{from}");
        assert!(!errors(en, &bad).is_empty(), "{from} -> {to} passes");
    }
}

#[test]
fn a_missing_and_an_extra_text_are_found_and_a_missing_one_shows_english() {
    const EN: Entries = &[("a", "one"), ("b", "two")];
    const XX: Entries = &[("a", "un"), ("c", "trois")];
    let catalogs = Catalogs {
        english: EN,
        others: &[("xx", Texts::Plain(XX))],
    };
    assert_eq!(
        catalog_errors(&catalogs, &[]),
        ["xx: no text for `b`", "xx: `c` is not an English id"]
    );
    assert_eq!(catalogs.text("xx", "b"), "two");
}

#[test]
fn a_language_holds_for_one_call_and_then_goes_back() {
    let thick = || tf("wall.what", &[("face", &3), ("t", &"0.50")]);
    let english = "face 3 is 0.50 mm thick";
    assert_eq!(thick(), english);
    let german = with_language("de-AT", || {
        assert_eq!(language(), "de");
        let dutch = with_language("NL", thick);
        assert_ne!(dutch, thick(), "each language has its own text");
        thick()
    });
    assert_ne!(german, english);
    assert!(german.contains("0.50 mm"), "{german}");
    assert_eq!(with_language("xx", thick), english);
    let stopped = std::panic::catch_unwind(|| with_language("de", || panic!("a check stops")));
    assert!(stopped.is_err());
    assert_eq!((language(), thick().as_str()), ("en", english));
}

/// A language whose counts need them has the few and many of every counted pair, read against
/// the pair's other text, and no id of its own beyond them (CamCraftLabs#1106).
#[test]
fn a_forms_language_has_the_few_and_many_of_every_counted_pair() {
    const ENGLISH: Entries = &[
        ("a.one", "{n} one"),
        ("a.other", "{n} many"),
        ("b.other", "{n} b"),
    ];
    const GOOD: Entries = &[
        ("a.few", "{n} fewo"),
        ("a.many", "{n} manyo"),
        ("a.one", "{n} uniq"),
        ("a.other", "{n} pluri"),
        ("b.other", "{n} b"),
    ];
    let catalogs = Catalogs {
        english: ENGLISH,
        others: &[("ru", Texts::Plain(GOOD))],
    };
    assert_eq!(catalog_errors(&catalogs, &[]), Vec::<String>::new());
    const WITHOUT_MANY: Entries = &[
        ("a.few", "{n} fewo"),
        ("a.one", "{n} uniq"),
        ("a.other", "{n} pluri"),
        ("b.other", "{n} b"),
    ];
    let catalogs = Catalogs {
        english: ENGLISH,
        others: &[("ru", Texts::Plain(WITHOUT_MANY))],
    };
    assert_eq!(catalog_errors(&catalogs, &[]), ["ru: no text for `a.many`"]);
    const EXTRA: Entries = &[
        ("a.few", "{n} fewo"),
        ("a.many", "{n} manyo"),
        ("a.one", "{n} uniq"),
        ("a.other", "{n} pluri"),
        ("b.other", "{n} b"),
        ("z.few", "{n} z"),
    ];
    let catalogs = Catalogs {
        english: ENGLISH,
        others: &[("ru", Texts::Plain(EXTRA))],
    };
    assert_eq!(
        catalog_errors(&catalogs, &[]),
        ["ru: `z.few` is not an English id"]
    );
}

/// Romanian says `2 locuri` and `20 de locuri` (`findings::plural`).
#[test]
fn a_romanian_count_has_its_de_from_20() {
    let places = |n: &str| with_language("ro", || tf("problems.place.other", &[("n", &n)]));
    assert_eq!([places("2"), places("20")], ["2 locuri", "20 de locuri"]);
    let machines = |n: &str| {
        let args: [(&str, &dyn std::fmt::Display); 3] = [("query", &"x"), ("n", &n), ("ids", &"")];
        with_language("ro", || tf("machine.many", &args))
    };
    assert!(machines("2").contains(" 2 mașini"), "{}", machines("2"));
    assert!(machines("20").contains(" 20 de mașini"));
}

/// `machinability make` reads only `yes` and `no` (src/make_command.rs), so the text that asks for
/// them says these two words in every language.
#[test]
fn the_answer_text_names_the_words_that_the_command_reads() {
    let mut wrong = Vec::new();
    for (tag, _) in CATALOGS.others {
        let text = CATALOGS.text(tag, "worksheet.answer");
        let words: Vec<&str> = text.split(|c: char| !c.is_ascii_alphabetic()).collect();
        if !words.contains(&"yes") || !words.contains(&"no") {
            wrong.push(format!("{tag}: {text}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The summary of a part with problems has no Latin full stop in Chinese, Japanese and Hindi.
#[test]
fn a_summary_has_the_full_stop_of_its_language() {
    let of = |tag: &str| {
        with_language(tag, || {
            machinability::summary::summary(1, "x", &["top".to_string()], &["y".to_string()])
        })
    };
    for (tag, start) in [("zh-CN", "X。 "), ("ja", "X。 "), ("hi", "X। ")] {
        assert!(of(tag).starts_with(start), "{}", of(tag));
        assert!(!of(tag).contains('.'), "{}", of(tag));
    }
    assert!(of("en").starts_with("X. "), "{}", of("en"));
}
