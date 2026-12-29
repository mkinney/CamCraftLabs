//! The Bulgarian catalog (locales/bg/; CamCraftLabs#1106): texts whose meaning the reads corrected,
//! one word for one thing, the sides of the part in their sentences, and no letter that only Russian
//! or Ukrainian has. The checks that hold for every language are in tests/translations.rs. No native
//! speaker wrote or read this list. Provenance: our own tests, after the reads beside the English for
//! CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, tf, with_language};

/// Every Bulgarian text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("bg", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the material only with coolant, not only this material
        ("worksheet.coolant.only", "материал само с", "само този"),
        // the workholding holds the loose part, never a hand
        ("hints.loose_part", "закрепете самия детайл", "дръжте"),
        // as long as the faces are near enough, not until they are
        ("mcp.input.vise_width", "стига двете", "докато"),
        // the faces share that height, it is not the total of the two
        ("hold.why", "се припокриват на поне", "обща височина"),
        // the faces span that height, they are not at it
        (
            "freeform.why",
            "обхващат {height} mm",
            "на височина {height}",
        ),
        // the step is a lower limit
        ("hints.one_tool", "поне {step} x", "от {step} x"),
        // the percent is of the full thread, not of the larger drill
        (
            "machinability.rule.MACH-THREAD-ENGAGE.why",
            "от пълния профил",
            "50 до 55 % от по-голямо",
        ),
        // the drill goes deeper by the tapered start of the tap
        (
            "room.table.why",
            "с дължината на заходната част",
            "резба със заходната",
        ),
        // stock left on the part to hold it by, not the raw block
        (
            "machinability.rule.MACH-CLAMP.why",
            "допълнителна прибавка",
            "заготовка",
        ),
        // the jaws bend the part, not the strip
        ("worksheet.hold.none.weak", "огънали детайла", "част от нея"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("bg", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/bg.json): a setup is an установ, a hole an отвор,
/// a tool or a wall that gives way does not do a sheet's огъване; and no letter that Bulgarian has not.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "установка",
        "дупк",
        "двойнозалепващ",
        "разрез",
        "валцован",
        "инструмент се огъва",
        "стена се огъва",
        "ы",
        "э",
        "ё",
        "і",
        "ї",
        "є",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("bg", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A side of the part stands after "откъм" and "за", so it is "горната страна" and not "горе"; and no
/// text puts a second "страна" beside the value.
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
        let text = CATALOGS.own("bg", id).unwrap_or_default();
        assert!(text.ends_with("та страна"), "{id}: {text}");
    }
    let twice: Vec<String> = texts()
        .into_iter()
        .filter(|(_, text)| text.contains("страна {side}") || text.contains("{side} страна"))
        .map(|(id, text)| format!("{id}: {text}"))
        .collect();
    assert!(twice.is_empty(), "{}", twice.join("\n"));
}

/// The tag with a region reads this catalog too.
#[test]
fn bg_bg_reads_the_bulgarian_texts() {
    for tag in ["bg", "bg-BG"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("bg", "горната страна"), "{tag}");
    }
}

fn group(count: usize) -> Group {
    Group {
        id: 0,
        rule_id: "MACH-FINISH".into(),
        severity: Severity::Note,
        title: String::new(),
        measured: None,
        limit: None,
        why: String::new(),
        count,
        findings: Vec::new(),
    }
}

/// The first line of a rating, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("bg", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 проблем на 1 място");
    assert_eq!(of(&[1, 1, 3]), "3 проблема на 5 места");

    let sides = ["горната страна".to_string(), "долната страна".to_string()];
    let clean = |n: usize| with_language("bg", || summary(0, "", &sides[..n], &[]));
    assert!(clean(1).contains("1 установ (горната страна)"));
    assert!(clean(2).contains("2 установа (горната страна, долната страна)"));
    for (id, n, word) in [
        ("sheet.what.one", 1, "огъване"),
        ("sheet.what.other", 21, "огъвания"),
    ] {
        let text = with_language("bg", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.ends_with(&format!("{n} {word}")), "{text}");
    }
}
