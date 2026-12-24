//! The Korean texts of the panel (locales/ko/; CamCraftLabs#1106): the count text, one word for
//! one thing, and the word the read corrected. The checks that hold for every language are in
//! tests/translations.rs. No native speaker wrote or read this list.
//! Provenance: our own tests, after the reads of CamCraftLabs#1106.

use machinability::text::with_language;
use machinability_plugin::text::{tlist, tn};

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
