//! The Korean texts of the panel (locales/ko/; CamCraftLabs#1106): the count text, one word for
//! one thing, and the words that the reads and reviews corrected. The checks that hold for every
//! language are in tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads of CamCraftLabs#1106 and the reviews of
//! CamCraftLabs#1241.

use machinability::text::with_language;
use machinability_plugin::text::{t, tlist, tn};

const PLACES: (&str, &str) = ("row.places.one", "row.places.other");

/// Korean does not mark the plural: one count text for every number, 21 too.
#[test]
fn a_count_shows_the_same_text_in_korean() {
    let of = |n: usize| with_language("ko", || tn(PLACES, n, &[]));
    for n in [1, 2, 5, 11, 21, 101] {
        assert_eq!(of(n), format!("위치 {n}개"));
    }
    assert_eq!(with_language("ko", || tlist(PLACES, 21, &[])), "위치 21개");
    assert_eq!(with_language("ko", || tlist(PLACES, 1, &[])), "위치 1개");
}

/// "Costly" says that making it costs more, as the machinability catalog says 고비용.
#[test]
fn a_severity_says_what_it_costs() {
    let costly = with_language("ko", || machinability_plugin::text::severity("costly"));
    assert_eq!(costly, "고비용");
}

/// Each row: the id, what the text must say, and what it said before, which means something else.
#[test]
fn a_panel_text_says_what_the_english_says() {
    for (id, says, wrong) in [
        // The list starts with the most points lost, not with the highest score.
        ("panel.findings", "감점 많은 순", "점수 높은 순"),
        // 모서리 is the word list's edge; the button rounds corners.
        ("ribbon.fix", "코너", "모서리"),
        // How easy the design is to mill, not how easily it is pushed.
        ("entry.rate.text", "밀링할 수 있는지", "밀리는지"),
        // The finish of a face, not the finishing pass.
        ("intent.finish", "표면 거칠기", "정삭"),
        ("field.intent.finish", "표면 거칠기", "정삭"),
        ("entry.intent.text", "표면 거칠기", "정삭"),
        ("entry.set-intent.text", "표면 거칠기", "정삭"),
        ("requirement.not_run.finish", "표면 거칠기", "정삭"),
        // One instruction: Confirm threads, with "all" in its remove field.
        ("error.threads.unreadable", "나사 확인에서", "거나"),
    ] {
        let text = with_language("ko", || t(id));
        assert!(text.contains(says), "{id} does not say {says}: {text}");
        assert!(!text.contains(wrong), "{id} still says {wrong}: {text}");
    }
}
