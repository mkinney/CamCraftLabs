//! Casting-note rendering and fallback (CamCraftLabs#711).
//! Provenance: our own regression cases against the existing English notes.

mod filled;
mod make_common;

use findings::Severity;
use mold::cast_notes::{notes, value_or_unknown};
use mold::catalog::CATALOGS;
use mold::data::{materials, processes};
use mold::rules::rules;

#[test]
fn casting_notes_keep_precision_sources_and_complete_sentences() {
    let r = rules().expect("rules");
    let mats = materials().expect("materials");
    let procs = processes().expect("processes");
    let part = make_common::part("thick");
    let hits = notes(
        &r,
        &part,
        "gravity-permanent",
        &procs.rows["gravity-permanent"],
        ("aluminium-a356", &mats.rows["aluminium-a356"]),
    )
    .expect("notes");
    let what = |rule| {
        hits.iter()
            .find(|h| h.finding.rule_id == rule)
            .expect("note")
            .finding
            .what
            .split_once(": ")
            .expect("title separator")
            .1
    };
    assert_eq!(hits.len(), 4);
    assert!(what("CAST-SHRINK").starts_with("the cavity is the part scaled by 1.300 % for "));
    assert!(what("CAST-SHRINK").ends_with(")"));
    assert!(what("CAST-MACHINING").contains("in ("));
    assert!(what("CAST-MACHINING").contains("mm) of stock; the part's largest size is "));
    assert!(what("CAST-COAT").starts_with("coat the mold before the pour: "));
    assert!(what("CAST-DRY").contains("675-790 C (permanent mold) ("));
    assert!(what("CAST-DRY").contains("; mold preheat: 315 C (permanent mold in the trials) ("));
    for hit in &hits {
        assert_eq!(hit.finding.severity, Severity::Note);
        assert!(
            hit.finding
                .location
                .detail
                .as_deref()
                .expect("place")
                .starts_with("whole part, centre (")
        );
    }
    filled::assert_filled(&hits.iter().map(|h| format!("{h:?}")).collect::<Vec<_>>());
}

#[test]
fn unknown_casting_values_and_absent_shrinkage_remain_explicit() {
    let r = rules().expect("rules");
    let mut mats = materials().expect("materials");
    let procs = processes().expect("processes");
    let row = mats.rows.get_mut("zamak-3").expect("zamak");
    row.values.remove("shrink");
    assert_eq!(
        value_or_unknown(&r, row, &["pour"]),
        ("not known (OPEN-ZAMAK-GRAVITY)".into(), false)
    );
    assert_eq!(
        value_or_unknown(&r, row, &["absent"]),
        (
            "not known (no source in data/mold/materials.json)".into(),
            false
        )
    );
    let hits = notes(
        &r,
        &make_common::part("thick"),
        "zamak-gravity",
        &procs.rows["zamak-gravity"],
        ("zamak-3", row),
    )
    .expect("notes");
    let what = |rule| {
        hits.iter()
            .find(|h| h.finding.rule_id == rule)
            .expect("note")
            .finding
            .what
            .split_once(": ")
            .expect("title separator")
            .1
    };
    assert_eq!(
        what("CAST-SHRINK"),
        "not known: no shrinkage for Zamak 3 in materials.json, so the cavity is not scaled"
    );
    assert!(what("CAST-DRY").contains("pour temperature of Zamak 3: not known (OPEN-ZAMAK-GRAVITY); mold preheat: not known (OPEN-ZAMAK-GRAVITY); it melts over 381-387 C (solidification range) ("));
    filled::assert_filled(&hits.iter().map(|h| format!("{h:?}")).collect::<Vec<_>>());
}

#[test]
fn every_casting_note_has_english_fallback() {
    let mut seen = 0;
    for (id, english) in CATALOGS.english {
        if id.starts_with("cast_note.") {
            for lang in ["", "en", "unknown-language"] {
                assert_eq!(CATALOGS.text(lang, id), *english, "{id} in {lang}");
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 12);
}
