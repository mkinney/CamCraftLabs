//! The Korean catalog (locales/ko/; CamCraftLabs#1106): what is Korean's own and the texts the
//! two reads corrected. The checks that hold for every language are in tests/translations.rs.
//! No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads of CamCraftLabs#1106.

mod data_ids;

use machinability::text::CATALOGS;

/// Korean does not mark the plural: one count text for every number, so `x.one` and `x.other`
/// are the same text in every counted pair the catalog holds.
#[test]
fn korean_has_one_count_text() {
    let mut ids: Vec<String> = data_ids::all().into_iter().map(|(id, _)| id).collect();
    ids.extend(CATALOGS.english.iter().map(|(id, _)| (*id).to_string()));
    let mut pairs = 0;
    for id in &ids {
        let Some(base) = id.strip_suffix(".one") else {
            continue;
        };
        if let (Some(one), Some(other)) = (
            CATALOGS.own("ko", id),
            CATALOGS.own("ko", &format!("{base}.other")),
        ) {
            assert_eq!(one, other, "{id}");
            pairs += 1;
        }
    }
    assert!(pairs > 5, "{pairs} counted pairs");
}

/// The texts the two reads corrected keep their correction.
#[test]
fn a_text_keeps_the_meaning_the_read_corrected() {
    let ko = |id: &str| CATALOGS.own("ko", id).unwrap_or("");
    // A larger scallop means a rougher required finish, not a finer one.
    let fix = ko("machinability.rule.MACH-FREEFORM-FINISH.suggestions.3ca2f06e.fix");
    assert!(fix.contains("더 거친 요구 표면 거칠기"), "{fix}");
    // Annealed tool steels say 풀림, never a word for quenching.
    for id in [
        "machinability.materials.materials.tool-steel-a2.name",
        "machinability.materials.materials.tool-steel-o1.name",
    ] {
        let text = ko(id);
        assert!(text.contains("풀림"), "{id}: {text}");
        assert!(!text.contains("담화"), "{id}: {text}");
    }
    // "Conventional boring bars" are ordinary bars, not up-milling bars.
    assert!(
        ko("bore.long.why").starts_with("일반 보링 바는"),
        "{}",
        ko("bore.long.why")
    );
    // Tapping is 탭 or 태핑, never 태깅 (tagging).
    for id in [
        "machinability.rule.MACH-THREAD.why",
        "machinability.rule.MACH-THREAD-ENGAGE.why",
        "thread.tough.what",
    ] {
        assert!(!ko(id).contains("태깅"), "{id}: {}", ko(id));
    }
    // The scallop left between passes is a 스캘럽.
    assert!(
        ko("freeform.scallop").starts_with("스캘럽"),
        "{}",
        ko("freeform.scallop")
    );
}
