//! The Turkish catalog (locales/tr/; CamCraftLabs#1106): texts whose meaning the reads corrected, one
//! word for one thing, the words round a filled value, and the two letters i. The checks that hold for
//! every language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::material_list::search;
use machinability::summary::summary;
use machinability::text::{CATALOGS, tf, with_language};

/// Every Turkish text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("tr", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // it fits in some orientation, not in any
        (
            "machinability.rule.MACH-STOCK.why",
            "en az bir konumda",
            "herhangi bir",
        ),
        // stop before the floor, not "stand on it"
        (
            "machinability.rule.MACH-DEEP-NARROW.suggestions.b9ea8303.fix",
            "tabana varmadan durun",
            "tabanın üstünde",
        ),
        // press the pin in, do not hammer it
        (
            "machinability.rule.MACH-SMALL-FEATURE.suggestions.8dd009da.fix",
            "presle geçirin",
            "çakın",
        ),
        // depths count from this top face, not "for this reason"
        (
            "worksheet.step.top.why",
            "bu üst yüzden başlayarak",
            " bu yüzden",
        ),
        // the handle of the vise, not of the spindle
        (
            "worksheet.start.program",
            "mengenenin kolunu çıkarın",
            "iş milinin kolu",
        ),
        // no coolant, not "otherwise"
        ("worksheet.coolant.only", "Soğutma sıvınız yoksa", ". Yoksa"),
        // a smaller bar is refused, a larger one is entered
        (
            "worksheet.stock.bar",
            "daha küçüğünü kullanmayın",
            "daha büyüğünü kullanmayın",
        ),
        // the plug tap, and not the taper tap
        (
            "thread.tough.why",
            "birinci kılavuz değil",
            "ikinci kılavuz değil",
        ),
        // a tap drill hole is a hole, not a drill
        ("tapped.proposed", "kılavuz altı deliği", "matkab"),
        ("hole.at_tap", "kılavuz altı deliği", "matkab"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("tr", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/tr.json): a tool is a takım, a machine a tezgah,
/// a setup a bağlama, a radius a yarıçap, a shape a biçim.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "radyüs",
        "kurulum",
        "alet",
        "cidar",
        "makine",
        "imbus",
        "çevrim süresi",
        "dış ana hat",
        "ekransız",
        "şekli ",
        "şekle ",
        "vidayı",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = findings::letters::lower("tr", text);
        let starts = |w: &str| {
            let mut at = lower.match_indices(w);
            at.any(|(i, _)| !lower[..i].ends_with(char::is_alphabetic))
        };
        let hit = wrong.iter().find(|w| starts(w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("tr", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A suffix has one of two or four vowels after the sound of the word before it, and a filled value is
/// not known: so none stands at one, with or without an apostrophe.
#[test]
fn no_suffix_stands_at_a_filled_value() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        for (at, _) in text.match_indices('}') {
            let after = text[at + 1..].trim_start_matches(['\'', '’', '-']);
            let joined: String = after.chars().take_while(|c| c.is_lowercase()).collect();
            // `{x}uin` and `M{d}x{pitch}` are a unit and a sign.
            if !["", "x", "uin"].contains(&joined.as_str()) {
                found.push(format!("{id}: {text}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// `yüz` is a face and also the number one hundred, so "3 yüz" is three hundred: a count has "adet"
/// between, and the number of a face stands before "numaralı".
#[test]
fn no_number_stands_beside_a_face() {
    let number = |word: &str| word.ends_with(|c: char| c.is_ascii_digit() || c == '}');
    let face = |word: &str| {
        let word = findings::letters::lower("tr", word);
        word.starts_with("yüz") && !word.starts_with("yüzey") && !word.starts_with("yüzde")
    };
    let mut found = Vec::new();
    for (id, text) in texts() {
        let words: Vec<&str> = text.split_whitespace().collect();
        for pair in words.windows(2) {
            if let [a, b] = pair
                && number(a)
                && face(b)
            {
                found.push(format!("{id}: {a} {b}: {text}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The first letter of a sentence and of a word in the middle of one: `i` and `İ`, `ı` and `I`.
#[test]
fn a_changed_first_letter_keeps_its_dot() {
    let (small, capital) = with_language("tr", || {
        let rules = machinability::rules::rules().expect("rules");
        let title = rules.rules["MACH-THIN-WALL"].title.clone();
        assert!(title.starts_with("İnce duvar"), "{title}");
        let small = findings::letters::lower_first("tr", &title);
        (small.clone(), groups::capital(&small))
    });
    assert!(small.starts_with("ince duvar"), "{small}");
    assert!(capital.starts_with("İnce duvar"), "{capital}");
}

/// A material is found with a capital or a small letter, and with i for ı.
#[test]
fn a_material_is_found_with_either_i() {
    let ids = |query: &str| -> Vec<String> {
        with_language("tr", || search(query))
            .expect("materials")
            .into_iter()
            .map(|e| e.id)
            .collect()
    };
    let steel = ids("paslanmaz çelik");
    assert!(!steel.is_empty());
    assert_eq!(ids("PASLANMAZ ÇELİK"), steel);
    let brass = ids("pirinç");
    assert!(!brass.is_empty());
    assert_eq!(ids("PİRİNÇ"), brass);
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

/// The first line of a rating, and the line of a part without problems: a noun is singular after
/// every number.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("tr", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 sorun (1 yer)");
    assert_eq!(of(&[1, 1, 3]), "3 sorun (5 yer)");

    let sides = ["üst".to_string(), "alt".to_string()];
    let clean = with_language("tr", || summary(0, "", &sides, &[]));
    assert!(
        clean.contains("tüm yüzlere ulaşılabilir: 2 bağlama (üst, alt)."),
        "{clean}"
    );
    for (id, n) in [("sheet.what.one", 1), ("sheet.what.other", 21)] {
        let text = with_language("tr", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.contains(&format!("{n} büküm")), "{text}");
    }
}
