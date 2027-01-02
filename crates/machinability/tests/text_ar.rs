//! The Arabic catalog (locales/ar/; CamCraftLabs#1106): texts whose meaning the reads corrected, one
//! word for one thing, the marks of a sentence, the digits, values that stand apart from the words, and
//! the two pages from right to left. The checks that hold for every language are in
//! tests/translations.rs. No native speaker wrote or read this list. Provenance: our own tests, after
//! the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, with_language};

/// Every Arabic text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("ar", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

fn is_letter(c: char) -> bool {
    ('\u{620}'..='\u{64a}').contains(&c)
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the jaws hold the lowest millimetres of the block, not what is under them
        ("worksheet.hold.block", "الجزء السفلي منها", "أسفل {grip}"),
        // the part was turned the wrong way, not the spindle
        (
            "worksheet.start.program.why",
            "تدوير القطعة",
            "اتجاه الدوران",
        ),
        // the slot makes the setup needless, it does not provide it
        ("hints.small_slot", "يغني عن", "يوفّر"),
        // the setup is named after the side of the tool; the side is not what is clamped
        ("holdways.panel", "وضعية التثبيت من {side}", "ثبّتها من"),
        // a crack starts there, not a slot
        (
            "machinability.rule.MACH-HARDEN.why",
            "يبدأ التشقق",
            "يبدأ الشق",
        ),
        // fewer sizes, not smaller ones
        (
            "machinability.rule.MACH-HOLE-FLAT-BOTTOM.suggestions.10e2deb6.trade_off",
            "بعدد أقل من المقاسات",
            "بمقاسات أقل",
        ),
        // the tabs are cut later, not the part
        (
            "machinability.rule.MACH-THIN-PART.suggestions.0373046d.fix",
            "واقطع هذه الجسور",
            "واقطعها",
        ),
        // in one piece, not hard
        ("way.pieces.cost", "مصمتة", "صلبة"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("ar", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/ar.json): a corner is a ركن and زاوية an angle, and
/// "mill it" is not افرزها, which also says "sort it". The digits are 0 to 9.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "زاوية داخلية",
        "زاوية خارجية",
        "زاوية حادة",
        "الزاوية الداخلية",
        "افرزها",
        "تفرزه",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let hit = wrong.iter().find(|w| text.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
        if text.contains(|c| matches!(c, '\u{660}'..='\u{669}' | '\u{6f0}'..='\u{6f9}')) {
            found.push(format!("{id}: an Arabic-Indic digit: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The comma, the semicolon and the question mark after an Arabic word are the Arabic ones, and a
/// question ends as one.
#[test]
fn a_sentence_has_the_marks_of_the_language() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        let chars: Vec<char> = text.chars().collect();
        let latin = |w: &[char]| is_letter(w[0]) && matches!(w[1], ',' | ';' | '?');
        if chars.windows(2).any(latin) {
            found.push(format!("{id}: {text}"));
        }
    }
    for (id, english) in data_ids::all() {
        let text = CATALOGS.own("ar", &id).unwrap_or_default();
        if english.ends_with('?') && !text.ends_with('؟') {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value stands apart from the words. `ب{depth}` would join a letter to a number, and with a dash
/// directly after a word a minus reads as the dash that joins them (docs/decisions/1106-joining-dash.md).
#[test]
fn no_letter_is_joined_to_a_value() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        let chars: Vec<char> = text.chars().collect();
        let joined = |w: &[char]| {
            is_letter(w[0]) && (w[1] == '{' || (w[1] == '-' && w[2] == '{'))
                || w[0] == '}' && is_letter(w[1])
        };
        if chars.windows(3).any(joined) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("ar", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A side of the part is "الجانب ..." and stands after "من", so no text puts a second "جانب" beside it.
#[test]
fn a_side_fits_in_its_sentence() {
    for id in [
        "side.top",
        "side.bottom",
        "side.left",
        "side.right",
        "side.front",
        "side.back",
    ] {
        let text = CATALOGS.own("ar", id).unwrap_or_default();
        assert!(text.starts_with("الجانب "), "{id}: {text}");
    }
    let twice: Vec<String> = texts()
        .into_iter()
        .filter(|(_, text)| text.contains("جانب {side}") || text.contains("{side} جانب"))
        .map(|(id, text)| format!("{id}: {text}"))
        .collect();
    assert!(twice.is_empty(), "{}", twice.join("\n"));
}

/// The tag with a region reads this catalog too.
#[test]
fn ar_eg_reads_the_arabic_texts() {
    for tag in ["ar", "ar-EG"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("ar", "الجانب العلوي"), "{tag}");
    }
}

/// Arabic has six forms after a number. The texts say "{n} of the places", which is right for each.
#[test]
fn the_headline_is_right_for_every_number() {
    let group = |count: usize| Group {
        id: 0,
        rule_id: "MACH-FINISH".into(),
        severity: Severity::Note,
        title: String::new(),
        measured: None,
        limit: None,
        why: String::new(),
        count,
        findings: Vec::new(),
    };
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("ar", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 من المشكلات في 1 من المواضع");
    assert_eq!(of(&[1, 1, 9]), "3 من المشكلات في 11 من المواضع");
    let sides = ["الجانب العلوي".to_string(), "الجانب السفلي".to_string()];
    let clean = with_language("ar", || summary(0, "", &sides, &[]));
    assert!(clean.contains("2 من وضعيات التثبيت (الجانب العلوي, الجانب السفلي)"));
}

/// Both pages run from right to left, and each of their texts can get the marks that keep its values in
/// order (findings::bidi).
#[test]
fn the_pages_run_from_right_to_left() {
    let path = format!(
        "{}/../../data/machinability/parts/machinability_demo.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let settings = machinability::Settings::default();
    let pages = with_language("ar", || {
        let (brep, analysis) = machinability::analyze_with_brep(&path, &settings).expect(&path);
        let sheet = machinability::worksheet::make("part", &brep, &settings, &Default::default());
        [
            machinability::page::html(&brep, &analysis),
            machinability::worksheet::page::html(&sheet.expect("a sheet"), None),
        ]
    });
    for page in pages {
        assert!(page.contains("<html lang=\"ar\" dir=\"rtl\">"));
        assert!(page.contains("<bdi dir=\"ltr\">"));
        assert!(findings::bidi::unmarked(&page).is_empty());
    }
}
