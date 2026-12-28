//! The width of a text in a panel (review of CamCraftLabs#1418): a Chinese, Japanese or Korean
//! character counts as two.
//! Provenance: our own tests.

use plugin_panel::width::of;
use plugin_panel::{WIDTH, wrap};

#[test]
fn a_wide_character_counts_as_two() {
    assert_eq!(of("abc"), 3);
    assert_eq!(of("Ø5,5 äß Щ"), 9);
    for text in ["薄い壁", "얇은벽", "壁太薄", "（１）"] {
        assert_eq!(of(text), 6, "{text}");
    }
    for text in [
        "壁が薄すぎて加工できません。工具が届きません。",
        "벽이 너무 얇아서 가공할 수 없습니다",
    ] {
        let rows = wrap(text, WIDTH);
        assert!(rows.len() > 1);
        assert!(rows.iter().all(|r| of(r) <= WIDTH), "{rows:?}");
        assert_eq!(rows.concat().replace(' ', ""), text.replace(' ', ""));
    }
    let long = "壁".repeat(50);
    assert_eq!(wrap(&long, WIDTH)[0].chars().count(), WIDTH / 2);
    // At least one character goes into a row, however narrow it is.
    assert_eq!(wrap("壁壁", 1), ["壁", "壁"]);
}
