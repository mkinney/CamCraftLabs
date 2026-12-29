//! The Norwegian Bokmål catalog (locales/no/; CamCraftLabs#1106): texts whose meaning the reads
//! corrected, one word for one thing, the sides of the part in their sentences, and the tags `nb` and
//! `nn`. The checks that hold for every language are in tests/translations.rs. No native speaker wrote
//! or read this list. Provenance: our own tests, after the reads beside the English for CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, tf, with_language};

/// Every Norwegian text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("no", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the thin section cracks, not the thick one
        (
            "harden.section.why",
            "det tynne partiet sprekker",
            "sprekker i det",
        ),
        // a relaxed finish on the named faces, not on the whole part
        ("finish.none.why", "på dem", "overflatefinish der"),
        // a setup with neither of the two, not one "without any of the parts"
        (
            "machinability.rule.MACH-HOLD.why",
            "verken det ene eller det andre",
            "uten noen av delene",
        ),
        // the draft equals the angle of the cutter, not the cutter
        (
            "machinability.rule.MACH-FREEFORM-FINISH.suggestions.a8cbad86.fix",
            "lik vinkelen på",
            "lik en standard",
        ),
        // a small step where the cuts meet, not an edge
        (
            "machinability.rule.MACH-DEEP-RADIUS.suggestions.73e8ebb9.trade_off",
            "et lite trinn",
            "kant",
        ),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("no", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word for one thing (scripts/plugin-text/words/no.json): a check is a kontroll, a setup an
/// oppspenning, an end mill an endefres; and a countersink or a counterbore says which it is.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "sjekk",
        "oppsett",
        "pinnefres",
        "maskinert",
        "radiusen",
        "flata ",
        "usikker",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let lower = text.to_lowercase();
        let hit = wrong.iter().find(|w| lower.contains(*w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
        for (at, _) in lower.match_indices("forsenk") {
            let before = lower[..at].trim_end();
            if !["plan", "konisk", "koniske"]
                .iter()
                .any(|w| before.ends_with(w))
            {
                found.push(format!("{id}: which forsenking: {text}"));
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
        assert_eq!(CATALOGS.text("no", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A side of the part stands after "fra", "mot" and "på", so it is "oversiden" and not "topp".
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
        let text = CATALOGS.own("no", id).unwrap_or_default();
        assert!(
            text.ends_with("siden") || text.ends_with(" side"),
            "{id}: {text}"
        );
    }
}

/// Both written forms of Norwegian read this catalog.
#[test]
fn nb_and_nn_read_the_norwegian_texts() {
    for tag in ["no", "nb", "nb-NO", "nn-NO"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("no", "oversiden"), "{tag}");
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
        with_language("no", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 problem på 1 sted");
    assert_eq!(of(&[1, 1, 3]), "3 problemer på 5 steder");

    let sides = ["oversiden".to_string(), "undersiden".to_string()];
    let clean = with_language("no", || summary(0, "", &sides, &[]));
    assert!(
        clean.contains("2 oppspenninger (oversiden, undersiden)"),
        "{clean}"
    );
    for (id, n) in [("sheet.what.one", 1), ("sheet.what.other", 21)] {
        let text = with_language("no", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.contains(&format!("{n} bøy")), "{text}");
    }
}
