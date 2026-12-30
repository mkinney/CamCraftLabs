//! The address in the notes of a page is a link that can be copied, also on a page that goes from
//! right to left (CamCraftLabs#1505, #1106). Provenance: our own tests.

use findings::bidi;
use machinability::page::{css, notes};

const ADDRESS: &str =
    "https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability.md#limits";

fn link(shown: &str) -> String {
    format!("<a href=\"{ADDRESS}\" target=\"_blank\" rel=\"noopener\">{shown}</a>")
}

/// The whole address stands in one left-to-right part inside the link, and its `href` is unchanged.
#[test]
fn the_address_stays_left_to_right_on_a_right_to_left_page() {
    let text = format!("ما لم يتم فحصه: {ADDRESS}");
    let made = format!("<p class=\"dim\" id=\"notes\">{}</p>", notes(&text));
    let shown = format!("<bdi dir=\"ltr\">{ADDRESS}</bdi>");
    let page = bidi::page(made.clone(), "ar");
    let want = format!(
        "<p class=\"dim\" id=\"notes\">ما لم يتم فحصه: {}</p>",
        link(&shown)
    );
    assert_eq!(page, want);
    // A left-to-right page has the plain link.
    assert!(made.contains(&link(ADDRESS)), "{made}");
    assert_eq!(bidi::page(made.clone(), "de"), made);
}

/// A long address goes on in the next line, and the style names no left or right side that would
/// stay behind when the page turns.
#[test]
fn the_style_wraps_the_notes_and_turns_with_the_page() {
    let css = css();
    let dim = css.split(".dim{").nth(1).and_then(|s| s.split('}').next());
    assert!(
        dim.is_some_and(|s| s.contains("overflow-wrap:anywhere")),
        "{dim:?}"
    );
    for side in [
        "padding-left",
        "margin-right",
        "border-left",
        "text-align:left",
    ] {
        assert!(!css.contains(side), "{side}");
    }
}
