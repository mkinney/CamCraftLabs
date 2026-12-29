//! The Russian catalog (locales/ru/; CamCraftLabs#1106): texts whose meaning a review found changed,
//! sentences joined from two texts, and one word for one thing. The checks that hold for every
//! language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the review of CamCraftLabs#1181.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};
use std::collections::BTreeMap;

/// Every text as id -> (English, Russian). A few or many text has the English of its pair.
fn texts() -> BTreeMap<String, (String, &'static str)> {
    let mut english: BTreeMap<String, String> = data_ids::all().into_iter().collect();
    for (id, en) in CATALOGS.english {
        english.insert(id.to_string(), en.to_string());
        if let Some(base) = id.strip_suffix(".other") {
            for form in ["few", "many"] {
                english.insert(format!("{base}.{form}"), en.to_string());
            }
        }
    }
    let ru = |id: &str| CATALOGS.own("ru", id);
    let all = english.into_iter();
    all.filter_map(|(id, en)| ru(&id).map(|text| (id, (en, text))))
        .collect()
}

/// The words of a text in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Each text says what the English says: (end of the id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_review_corrected() {
    const RULES: &str = "machinability.rule.";
    let rows: &[(&str, &str, &str)] = &[
        (
            "MACH-THIN-PART.suggestions.08f27599.fix",
            "последней",
            "последовательно",
        ),
        (
            "MACH-SHARP-CORNER.suggestions.fed5a2ff.fix",
            "протягиванием",
            "браширов",
        ),
        ("hold.what", "параллельных граней для зажима", "прихват"),
        ("hold.measure", "параллельных граней для зажима", "прихват"),
        (
            "plan.hold.none",
            "параллельных граней для зажима",
            "пары зажима",
        ),
        (
            "solidcraft.no_start",
            "в переменной MACHINABILITY_SOLIDCRAFT",
            "в её команду",
        ),
        (
            "solidcraft.failed",
            "в переменной MACHINABILITY_SOLIDCRAFT",
            "в её команду",
        ),
        ("thread.tough.why", "не черновой метчик", "конический"),
        (
            "MACH-HOLE-CROSS.suggestions.76dbe074.fix",
            "подторцованную площадку",
            "потай",
        ),
        (
            "MACH-FREEFORM-FINISH.why",
            "баллы растут",
            "Замечание растёт",
        ),
        (
            "MACH-SHEET-HOLE.suggestions.6d262d76.fix",
            "не меньше толщины",
            "шире",
        ),
        (
            "MACH-SHEET-HOLE.suggestions.1bc3c4a2.fix",
            "не менее 1.5 толщины",
            "шире",
        ),
        (
            "MACH-SMALL-FEATURE.suggestions.a162baec.fix",
            "не меньше диаметра",
            "шире",
        ),
        (
            "MACH-CLAMP.suggestions.4fa8f274.fix",
            "ласточкин хвост",
            "лапк",
        ),
        (
            "machinability.finish.grades.4d716d1e.use",
            "посадочные места подшипников",
            "дорожк",
        ),
        (
            "machinability.finish.processes.e6f67a65.not_for",
            "деформированная",
            "мягкой обработки",
        ),
        ("corner.sharp.what", "направление: {axis}", "вдоль"),
        // "a radius down to {r}": {r} is the smallest radius, not the largest
        ("sheet.corner.what.few", "наименьший радиус {r}", "до {r}"),
        ("sheet.corner.what.many", "наименьший радиус {r}", "до {r}"),
        ("sheet.corner.what.one", "наименьший радиус {r}", "до {r}"),
        ("sheet.corner.what.other", "наименьший радиус {r}", "до {r}"),
        (
            "bore.blind.why",
            "просверленное или начерно обработанное",
            "вырезан",
        ),
        (
            "mcp.input.coolant",
            "значение берётся из них",
            "заполняется",
        ),
        ("hole.through", "исправлений.", "материал под дном имеет {"),
    ];
    let all = texts();
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let id = match id.starts_with("MACH-") {
            true => format!("{RULES}{id}"),
            false => id.to_string(),
        };
        let text = all[&id].1;
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing. Each row: the forms of the wrong word, and the English words that make
/// it right in a text.
#[test]
fn one_thing_has_one_name() {
    let rows: &[(&str, &[&str])] = &[
        // a finding is a замечание
        (
            "находка находки находке находку находкой находок находкам находками находках",
            &[],
        ),
        // the tool is a фреза; a фрезер is the machine or its operator
        (
            "фрезер фрезера фрезеру фрезером фрезере фрезерой фрезеры",
            &[],
        ),
        // a резец turns
        (
            "резец резца резцу резцом резце резцы резцов резцовым",
            &["chased", "single-point"],
        ),
        // a thread insert is a вставка
        ("вкладка вкладки вкладке вкладку вкладкой", &[]),
        // the scallop is a гребешок, the step a шаг
        (
            "ступенька ступеньки ступеньке ступеньку ступенькой ступенек ступеньками",
            &[],
        ),
        // a feature is an элемент
        (
            "свойство свойства свойстве свойству свойством",
            &["properties"],
        ),
        // a design is a проект; a чертёж is a drawing
        (
            "чертёж чертежа чертежу чертежом чертеже чертежи",
            &["drawing", "drawn"],
        ),
        ("холоднотянутая холоднотянутую холодную", &[]),
    ];
    let mut found = Vec::new();
    for (id, (en, text)) in texts() {
        let (en, text_words) = (en.to_lowercase(), words(text));
        for (wrong, right_with) in rows {
            let wrong: Vec<&str> = wrong.split(' ').collect();
            let hit = text_words.iter().find(|w| wrong.contains(&w.as_str()));
            if let Some(word) = hit
                && !right_with.iter().any(|w| en.contains(w))
            {
                found.push(format!("{id}: {word}: {text}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A value comes in the nominative, so no preposition or noun that asks for another case stands
/// before it.
#[test]
fn a_filled_value_has_its_case() {
    let wrong = [
        "в {material}",
        "для {material}",
        "со стороны {side}",
        "установка {side}",
        "своим {side}",
        "инструмента {side}",
        "вид с {view}",
        "(с {sides})",
        "в {places}",
        "нужно {setups}",
        "на {faces}",
        "для {faces}",
        "гранях {faces}",
        "требует {need}",
        "Просверлите {first} первым",
    ];
    let mut found = Vec::new();
    for (id, (_, text)) in texts() {
        let lower = text.to_lowercase();
        let hit = |w: &&&str| {
            let w = w.to_lowercase();
            let at = |(i, _): (usize, &str)| !lower[..i].ends_with(char::is_alphabetic);
            lower.match_indices(w.as_str()).any(at)
        };
        found.extend(wrong.iter().find(hit).map(|w| format!("{id}: {w}: {text}")));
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

/// The first line of a rating: `3 проблемы (5 мест)`, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("ru", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 проблема (1 место)");
    assert_eq!(of(&[1, 1]), "2 проблемы (2 места)");
    assert_eq!(of(&[1, 1, 3]), "3 проблемы (5 мест)");
    assert_eq!(of(&[1, 1, 1, 1, 17]), "5 проблем (21 место)");
    assert_eq!(of(&[1; 21]), "21 проблема (21 место)");
    assert_eq!(of(&[]), "нет замечаний");

    let clean = |n: usize| {
        let sides = vec!["верх".to_string(); n];
        with_language("ru", || summary(0, "", &sides, &[]))
    };
    assert!(clean(1).contains("достижимы за 1 установку (верх)."));
    assert!(clean(2).contains("достижимы за 2 установки (верх, верх)."));
    assert!(clean(5).contains("достижимы за 5 установок ("));
}

/// The code writes the label of a coolant in lower case, which an abbreviation (СОЖ) does not bear.
#[test]
fn a_coolant_label_has_no_abbreviation() {
    for (id, _) in CATALOGS.english {
        if id.starts_with("coolant.label.") {
            let text = CATALOGS.own("ru", id).unwrap_or_default();
            assert!(!text.is_empty() && !text.contains("СОЖ"), "{id}: {text}");
        }
    }
}

/// A count in the instrumental: `с 1 сгибом`, `с 2 сгибами`, `с 5 сгибами`.
#[test]
fn a_sheet_has_its_bends_in_the_right_case() {
    let of =
        |id: &'static str, n: usize| with_language("ru", || tf(id, &[("t", &"2.00"), ("n", &n)]));
    for (id, n, end) in [
        ("sheet.what.one", 1, "с 1 сгибом"),
        ("sheet.what.other", 5, "с 5 сгибами"),
    ] {
        assert!(of(id, n).ends_with(end), "{}", of(id, n));
    }
    for id in ["sheet.what.few", "sheet.what.many"] {
        let text = CATALOGS.own("ru", id).unwrap_or_default();
        assert!(text.ends_with("с {n} сгибами"), "{id}: {text}");
    }
}

/// Wrong agreement, a lost letter, a lost space.
#[test]
fn the_typing_errors_of_the_review_are_gone() {
    let wrong = [
        "глубокое элемент",
        "круглого бобышка",
        "стандартные диаметра",
        "нестандартные диаметра",
        "Ушко такой узкой",
        "менеепрочна",
        "илигнутого",
        "рядом сгибом",
        "со каждого",
        "по длину",
        "близко её",
        "толстая тончайшая",
        "нагибочн",
        "3D грани",
        "3D граней",
    ];
    let mut found = Vec::new();
    for (id, (_, text)) in texts() {
        let hit = wrong.iter().find(|w| text.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
