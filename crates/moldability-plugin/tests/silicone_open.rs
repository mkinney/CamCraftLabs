//! "Ready to make" does not stand over a silicone mold when a part of its check could not run or
//! could not judge (CamCraftLabs#961, after CamCraftLabs#1386): a built mold that could not be
//! looked at, a stretch with no elongation at break that holds, and a shape that the board
//! closes. The saved report says each, and has the lines of the check.
//! Provenance: our own tests on our own parts (data/mold/examples).

use moldability_plugin::options::settings;
use moldability_plugin::page::html;
use moldability_plugin::{Checked, check};
use serde_json::{Value, json};

const OPEN: &str = "Not ready: check incomplete";

fn checked_with(part: &str, values: &Value, refused: Option<&str>) -> Checked {
    let p = format!(
        "{}/../../data/mold/examples/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(p).expect("a part");
    let mut s = settings(values).expect("settings");
    s.silicone.built_refused = refused.map(String::from);
    check(&text, &s, &["Part".to_string()], &[]).expect("check")
}

fn checked(part: &str, values: &Value) -> Checked {
    checked_with(part, values, None)
}

/// The answer, the tab Fix and the saved report all say `why`.
fn not_ready(c: &Checked, why: &str) {
    let open = c.panel.steps.open.join("\n");
    assert!(open.contains(why), "no {why:?} in {open}");
    assert_eq!(c.panel.steps.top()[0], OPEN);
    let page = html(c);
    assert!(page.contains(OPEN) && !page.contains("Ready to make"));
    assert!(page.contains(why), "no {why:?} in the report");
}

#[test]
fn an_undercut_with_no_known_elongation_is_not_ready() {
    // The user's own silicone with nothing typed: 25 % of stretch was compared with nothing.
    let own = checked("grooved-ring", &json!({"process": "resin-silicone"}));
    assert_eq!(own.reply["findings"][0]["severity"], "note");
    not_ready(&own, "no elongation at break is known for the silicone");
    // With the elongation typed the stretch is judged, and nothing is open.
    let typed = json!({"process": "resin-silicone", "elongation": 300});
    let c = checked("grooved-ring", &typed);
    assert!(c.panel.steps.open.is_empty(), "{:?}", c.panel.steps.open);
    // A part without an undercut needs no elongation.
    let plain = checked(
        "blind-pocket",
        &json!({"process": "resin-silicone", "pull": "+z", "off_board": true}),
    );
    assert!(
        plain.panel.steps.open.is_empty(),
        "{:?}",
        plain.panel.steps.open
    );
}

#[test]
fn a_silicone_with_filler_and_only_the_fresh_elongation_is_not_ready() {
    let fresh =
        json!({"process": "resin-silicone", "silicone": "smooth-sil-940", "silicone_filled": true});
    not_ready(
        &checked("grooved-ring", &fresh),
        "only the elongation at break of the fresh silicone is known",
    );
    let own = json!({"process": "resin-silicone", "silicone": "smooth-sil-940", "silicone_filled": true, "elongation": 150});
    let c = checked("grooved-ring", &own);
    assert!(c.panel.steps.open.is_empty(), "{:?}", c.panel.steps.open);
}

#[test]
fn a_shape_that_the_board_closes_is_not_ready() {
    let c = checked(
        "blind-pocket",
        &json!({"process": "resin-silicone", "pull": "+z"}),
    );
    assert_eq!(c.reply["finding_count"], 0);
    not_ready(&c, "The board closes 3.60 cm3 under the part");
}

#[test]
fn a_built_mold_that_could_not_be_checked_is_not_ready() {
    let values = json!({"process": "resin-silicone", "silicone": "smooth-sil-940", "pull": "+z", "off_board": true});
    let reason = "No silicone piece lies on the part.";
    let c = checked_with("blind-pocket", &values, Some(reason));
    not_ready(
        &c,
        "The built mold is not checked: No silicone piece lies on the part.",
    );
}

#[test]
fn the_saved_report_has_the_lines_of_the_check() {
    let values = json!({"process": "resin-silicone", "silicone": "smooth-sil-940", "backing": "bbdino-super-elastic"});
    let c = checked("grooved-ring", &values);
    let page = html(&c);
    assert!(page.contains("What the check measured"));
    for line in &c.panel.details {
        let said = plugin_panel::page::esc(line);
        assert!(page.contains(&said), "no {line:?} in the report");
    }
}

/// The reply carries the same sentences as the panel, and whether Make mold can work: another
/// program sees that the check is not whole though `rating.verdict` is of the findings alone
/// (CamCraftLabs#1693).
#[test]
fn the_reply_has_the_open_sentences() {
    let values = json!({"process": "resin-silicone", "material": "smooth-cast-300", "pull": "+z"});
    let c = checked_with("blind-pocket", &values, Some("the mold is too large"));
    let mut reply = json!({});
    moldability_plugin::reply::state(&mut reply, &c.panel);
    assert_eq!(reply["mold_ready"], json!(c.panel.mold_ready));
    assert_eq!(reply["open"], json!(c.panel.steps.open));
    let open = reply["open"].as_array().expect("open");
    assert!(!open.is_empty(), "{reply}");
}
