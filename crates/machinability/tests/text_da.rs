//! The Danish catalog (locales/da/; CamCraftLabs#1106): texts whose meaning the reads corrected, one
//! word for one thing, the sides of the part in their sentences, and no Norwegian spelling. The checks
//! that hold for every language are in tests/translations.rs. No native speaker wrote or read this
//! list. Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, tf, with_language};

/// Every Danish text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("da", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the material only with coolant, not only this material
        (
            "worksheet.coolant.only",
            "må kun skæres med kølemiddel",
            "kun dette",
        ),
        // faster only when it sounds good, not only in small steps
        (
            "worksheet.values.why",
            "Sæt kun omdrejningstallet op, når",
            "kun op i små",
        ),
        // the fine finish only on some faces, not only the fine finish
        (
            "machinability.rule.MACH-FINISH.suggestions.7dfb88b1.fix",
            "kun på de flader",
            "Angiv kun",
        ),
        // clamped only once, not once more
        (
            "machinability.rule.MACH-HOLD.suggestions.164a0ff3.fix",
            "kun skal spændes op én gang",
            "op én gang til",
        ),
        // stock left on the part to hold it by, not the raw block
        (
            "machinability.rule.MACH-CLAMP.why",
            "overmål, der bliver siddende",
            "råemne",
        ),
        // the way to hold the part in the setup of a side, not "hold the top side"
        ("holdways.panel", "fastspænding, {side}", "hold {side}"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("da", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/da.json): a check is a kontrol, a setup an
/// opspænding, an end mill a skaftfræser; a countersink or a counterbore says which it is; and no
/// word is the Norwegian one.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "tjek",
        "opsætning",
        "pindfræser",
        "modslip",
        "usikker",
        "fremføring",
        "titanium",
        "fiksturet",
        "verktøy",
        "vinkelrett",
        "tykkelsen på veggen",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        // `titanium-6al4v` is the id of a material, which the usage text names.
        let plain = lower.replace("titanium-", "");
        let hit = wrong.iter().find(|w| plain.contains(*w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
        for (at, _) in lower.match_indices("forsænk") {
            let before = lower[..at].trim_end();
            if !["plan", "konisk", "koniske", "cylindrisk", "cylindriske"]
                .iter()
                .any(|w| before.ends_with(w))
            {
                found.push(format!("{id}: which forsænkning: {text}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("da", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A side of the part stands after "fra", "mod" and "på", so it is "oversiden" and not "top".
#[test]
fn a_side_fits_in_its_sentence() {
    let ids = [
        "side.top",
        "side.bottom",
        "side.left",
        "side.right",
        "side.front",
        "side.back",
    ];
    for id in ids {
        let text = CATALOGS.own("da", id).unwrap_or_default();
        assert!(
            text.ends_with("siden") || text.ends_with(" side"),
            "{id}: {text}"
        );
    }
}

/// The tag with a region reads this catalog too.
#[test]
fn da_dk_reads_the_danish_texts() {
    for tag in ["da", "da-DK"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("da", "oversiden"), "{tag}");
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
        with_language("da", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problem på 1 sted");
    assert_eq!(of(&[1, 1, 3]), "3 problemer på 5 steder");

    let sides = ["oversiden".to_string(), "undersiden".to_string()];
    let clean = with_language("da", || summary(0, "", &sides, &[]));
    assert!(
        clean.contains("2 opspændinger (oversiden, undersiden)"),
        "{clean}"
    );
    for (id, n) in [("sheet.what.one", 1), ("sheet.what.other", 21)] {
        let text = with_language("da", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.contains(&format!("{n} bukning")), "{text}");
    }
}
