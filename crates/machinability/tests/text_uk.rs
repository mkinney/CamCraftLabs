//! The Ukrainian catalog (locales/uk/; CamCraftLabs#1106): texts whose meaning the reads found
//! changed, the texts of a count, and one word for one thing. The checks that hold for every
//! language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::{Severity, plural};
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Ukrainian text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let mut ids: Vec<String> = data_ids::all().into_iter().map(|(id, _)| id).collect();
    for (id, _) in CATALOGS.english {
        ids.push(id.to_string());
        if let Some(base) = id.strip_suffix(".other") {
            ids.extend(["few", "many"].map(|form| format!("{base}.{form}")));
        }
    }
    let own = |id: String| CATALOGS.own("uk", &id).map(|text| (id, text));
    ids.into_iter().filter_map(own).collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the workholding holds the loose part, never a hand
        ("hints.loose_part", "закріпіть саму деталь", "тримайте"),
        // the stop instruction names what to stop
        ("worksheet.listen", "зупиніть верстат", "зупиніть."),
        // the value is the diameter of the hole, not of the clearance
        ("cbore.diameter.what", "отвором D{hole}", "зазором D"),
        ("cbore.shallow.what", "отвором D{hole}", "зазором D"),
        // the faces span that height, they are not at it
        (
            "freeform.why",
            "із перепадом висоти {height} mm",
            "на висоті",
        ),
        // the second of the two cuts is the interrupted one
        (
            "machinability.rule.MACH-HOLE-CROSS.suggestions.5c1e0344.trade_off",
            "Прохід, який виконують другим, переривчастий",
            "пізніше",
        ),
        // a range, not one of two values
        ("thread.deep.why", "1.5-2 діаметри", "1.5 або 2"),
        // the radius of the corner grows, not its angle
        ("tool_room.slim", "збільште радіус кута", "кут більшим"),
        // a hole looks like a tap hole, not like a drill
        ("tapped.proposed", "отвір під різьбу", "свердло"),
        ("tapped.confirmed", "отвір під різьбу", "свердло"),
        // the value is the name of a side ("верхня"), not a letter as in the other {axis} texts
        ("corner.sharp.what", "напрямок: {axis}", "уздовж"),
        // right for each limit that a machine can have
        (
            "worksheet.too_far.why",
            "Відношення глибини до товщини",
            "{most} раз",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("uk", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing: a setup is an установ, a pocket a кишеня, a folder a тека, a wall that
/// leans has an ухил; and no letter that only Russian has.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "установка",
        "установки",
        "установку",
        "карман",
        "папк",
        "уклон",
        "проект",
        "об/хв",
        "ы",
        "э",
        "ъ",
        "ё",
        "\u{2019}",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value comes in the nominative, so no preposition or noun that asks for another case stands
/// right before it. A material may follow its own noun ("матеріал сталь 1018").
#[test]
fn a_filled_value_has_its_case() {
    let before_a_case = [
        "в",
        "у",
        "з",
        "зі",
        "із",
        "на",
        "для",
        "від",
        "до",
        "над",
        "під",
        "при",
        "через",
        "уздовж",
        "вздовж",
        "сторони",
        "стороні",
        "стороною",
    ];
    let named = [
        "{material}",
        "{side}",
        "{view}",
        "{faces}",
        "{sides}",
        "{places}",
        "{tool}",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        for value in named {
            for (at, _) in text.match_indices(value) {
                let before = text[..at].strip_suffix(' ').unwrap_or_default();
                let word = before.rsplit([' ', '\n', '(']).next().unwrap_or_default();
                if before_a_case.contains(&word.to_lowercase().as_str()) {
                    found.push(format!("{id}: {word} {value}: {text}"));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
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

/// The first line of a rating: `3 проблеми (5 місць)`, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("uk", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 проблема (1 місце)");
    assert_eq!(of(&[1, 1]), "2 проблеми (2 місця)");
    assert_eq!(of(&[1, 1, 3]), "3 проблеми (5 місць)");
    assert_eq!(of(&[1, 1, 1, 1, 17]), "5 проблем (21 місце)");
    assert_eq!(of(&[1; 21]), "21 проблема (21 місце)");

    let clean = |n: usize| {
        let sides = vec!["верхня".to_string(); n];
        with_language("uk", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("досяжні, 1 установ (верхня)."));
    assert!(clean(2).contains("досяжні, 2 установи (верхня, верхня)."));
    assert!(clean(5).contains("досяжні, 5 установів ("));
}

/// A count of bends: `1 згин`, `2 згини`, `5 згинів`; 21 is as 1, and 22 as 2.
#[test]
fn a_sheet_has_its_bends_in_the_right_form() {
    const FORMS: (&str, &str, &str, &str) = (
        "sheet.what.one",
        "sheet.what.few",
        "sheet.what.many",
        "sheet.what.other",
    );
    let of = |n: usize| {
        let id = plural::pick(&CATALOGS, "uk", n, FORMS);
        with_language("uk", || tf(id, &[("t", &"2.00"), ("n", &n)]))
    };
    for (n, end) in [
        (1, "1 згин"),
        (2, "2 згини"),
        (4, "4 згини"),
        (5, "5 згинів"),
        (11, "11 згинів"),
        (21, "21 згин"),
        (22, "22 згини"),
    ] {
        assert_eq!(of(n), format!("деталь — це лист 2.00 mm, {end}"));
    }
}

/// The many text of a count is the text of its other: the two may not drift apart.
#[test]
fn many_and_other_are_one_text() {
    for (id, _) in CATALOGS.english {
        if let Some(base) = id.strip_suffix(".other")
            && let Some(many) = CATALOGS.own("uk", &format!("{base}.many"))
        {
            assert_eq!(CATALOGS.own("uk", id), Some(many), "{id}");
        }
    }
}

/// The code writes the label of a coolant in lower case, which an abbreviation (МОР) does not bear.
#[test]
fn a_coolant_label_has_no_abbreviation() {
    for (id, _) in CATALOGS.english {
        if id.starts_with("coolant.label.") {
            let text = CATALOGS.own("uk", id).unwrap_or_default();
            assert!(!text.is_empty() && !text.contains("МОР"), "{id}: {text}");
        }
    }
}
