//! The Finnish catalog (locales/fi/; CamCraftLabs#1106): texts whose meaning the reads corrected, one
//! word for one thing, the filled values, which take no case ending, and the partitive after a number.
//! The checks that hold for every language are in tests/translations.rs. No native speaker wrote or
//! read this list. Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, tf, with_language};

/// Every Finnish text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("fi", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the jaws touch so much of the height, not "at that height"
        (
            "worksheet.hold.jaws",
            "osan korkeudesta {grip} mm",
            "korkeudelta",
        ),
        (
            "worksheet.hold.jaws_low",
            "osan korkeudesta {grip} mm",
            "korkeudelta",
        ),
        (
            "machinability.rule.MACH-THIN-PART.why",
            "osan korkeudesta",
            "korkeudelta",
        ),
        // the hole looks like a hole for a thread, not like a drill
        ("tapped.proposed", "alkureiältä", "poralta"),
        ("tapped.confirmed", "alkureikä", "pora"),
        // the fault is easy to mend, not the screw
        ("worksheet.check.holes.why", "vika on helppo", "Ruuvi, joka"),
        // the direction is an axis or a side of the part ("vasen puoli")
        ("corner.sharp.what", "suunta {axis}", "suuntainen"),
        // the cuts meet, not the chips
        (
            "machinability.rule.MACH-DEEP-RADIUS.suggestions.73e8ebb9.trade_off",
            "jyrsinnät kohtaavat",
            "lastut",
        ),
        // the cutting is interrupted, not the chip
        (
            "machinability.rule.MACH-HOLE-CROSS.suggestions.5c1e0344.trade_off",
            "lastuaminen on katkonaista",
            "lastu on",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("fi", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/fi.json): shaking is värinä, a clamp a
/// kiinnitysrauta, a burr a jäyste, lapping hierto and roller burnishing rullakiillotus.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "täris",
        "tärin",
        "kiinnitin",
        "purse",
        "läpp",
        "rullaus",
        "sivua kohti",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(*w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A filled value is a word in the nominative, and its ending would follow its vowels: so no ending
/// stands at one, with or without a colon, and none at a unit.
#[test]
fn no_case_ending_stands_at_a_filled_value() {
    let mut found = Vec::new();
    for (id, text) in texts() {
        for (at, _) in text.match_indices('}') {
            let after = text[at + 1..].trim_start_matches([':', '-']);
            let joined: String = after.chars().take_while(|c| c.is_lowercase()).collect();
            // `M{d}x{pitch}`, `{x}uin`, and a compound after a hyphen: `{thread}-kierretappi`.
            let compound = text[at + 1..].starts_with('-') && joined.len() > 6;
            if !(joined.is_empty() || ["x", "uin"].contains(&joined.as_str()) || compound) {
                found.push(format!("{id}: ending {joined}: {text}"));
            }
        }
        if text.contains("mm:") {
            found.push(format!("{id}: ending at a unit: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// After any number but 1 the noun is in the partitive singular: 1 kohta, 3 kohtaa.
#[test]
fn a_count_takes_the_partitive() {
    let rows = [
        ("problems.place.one", 1, "1 kohta"),
        ("problems.place.other", 3, "3 kohtaa"),
        ("report.faces.one", 1, "1 pinta"),
        ("report.faces.other", 3, "3 pintaa"),
        ("tapped.holes.one", 1, "1 reikä"),
        ("tapped.holes.other", 3, "3 reikää"),
    ];
    for (id, n, want) in rows {
        let got = with_language("fi", || tf(id, &[("n", &n)]));
        assert_eq!(got, want, "{id}");
    }
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("fi", id), CATALOGS.text("en", id), "{id}");
    }
}

/// The tag with a region reads this catalog too.
#[test]
fn fi_fi_reads_the_finnish_texts() {
    for tag in ["fi", "fi-FI"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("fi", "yläpuoli"), "{tag}");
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
        with_language("fi", || groups::summary(&all))
    };
    let (one, more) = (of(&[1]), of(&[1, 1, 3]));
    assert!(
        one.contains("1 ongelma") && one.contains("1 kohta"),
        "{one}"
    );
    assert!(
        more.contains("3 ongelmaa") && more.contains("5 kohtaa"),
        "{more}"
    );

    let sides = ["yläpuoli".to_string(), "alapuoli".to_string()];
    let clean = with_language("fi", || summary(0, "", &sides, &[]));
    assert!(
        clean.contains("2 kiinnitystä (yläpuoli, alapuoli)"),
        "{clean}"
    );
}
