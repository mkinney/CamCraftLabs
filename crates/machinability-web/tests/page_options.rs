//! The page's settings and the checker agree (CamCraftLabs#328): every value that the page's
//! "Tool directions" list can send is accepted by the web entry point, and the page's example part
//! gives a score with the page's default settings. Our own test; it reads web/index.html itself.

use machinability_web::analyze_json;
use serde_json::Value;

fn part(name: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn answer(step_text: &str, options: &str) -> Value {
    serde_json::from_str(&analyze_json("example.step", step_text, options))
        .expect("the answer is JSON")
}

/// The `<option value>`s of `<select id="{id}">` in the page, and the one marked `selected`.
fn page_select(id: &str) -> (Vec<String>, Vec<String>) {
    let html = include_str!("../web/index.html");
    let start = html
        .find(&format!("<select id=\"{id}\""))
        .unwrap_or_else(|| panic!("index.html has no <select id=\"{id}\">"));
    let body = &html[start..start + html[start..].find("</select>").expect("</select>")];
    let (mut all, mut selected) = (Vec::new(), Vec::new());
    for opt in body.split("<option value=\"").skip(1) {
        let (value, rest) = opt.split_once('"').expect("a closed value");
        all.push(value.to_string());
        if rest.starts_with(" selected") {
            selected.push(value.to_string());
        }
    }
    (all, selected)
}

/// CamCraftLabs#328: every "Tool directions" value that the page can send (web/directions.js:
/// the 4-axis choice adds the rotary axis and the re-clamp) is accepted by the web entry point.
#[test]
fn every_tool_directions_choice_of_the_page_is_accepted() {
    let (choices, default) = page_select("directions");
    let (rotaries, _) = page_select("rotary");
    assert_eq!(default, ["top"], "the page's default choice");
    assert!(
        choices.len() >= 4 && rotaries.len() >= 2,
        "{choices:?} {rotaries:?}"
    );
    let mut sent = Vec::new();
    for c in &choices {
        if c != "4axis" {
            sent.push(c.clone());
            continue;
        }
        for a in &rotaries {
            sent.push(format!("4axis-{a}"));
            sent.push(format!("4axis-{a}-reclamp"));
        }
    }
    let text = part("undercut");
    for d in &sent {
        let a = answer(&text, &format!("{{\"directions\":\"{d}\"}}"));
        assert_eq!(a["ok"], true, "directions \"{d}\" refused: {a}");
        assert!(a["analysis"]["score"].is_number(), "{d}");
    }
}

/// CamCraftLabs#328: the example part of the page (build.sh copies undercut.step to example.step)
/// loads with the page's default settings and gives a score.
#[test]
fn the_example_part_gives_a_score_with_the_page_defaults() {
    let build = include_str!("../build.sh");
    assert!(
        build.contains("cp data/machinability/parts/undercut.step \"$out/example.step\""),
        "build.sh no longer copies undercut.step as the example"
    );
    let html = include_str!("../web/index.html");
    let radius = html
        .split("<input id=\"radius\"")
        .nth(1)
        .and_then(|s| s.split(" value=\"").nth(1))
        .and_then(|s| s.split('"').next())
        .expect("the radius input has a value");
    let material = page_select("material").0.remove(0);
    let (_, default) = page_select("directions");
    let options = format!(
        "{{\"directions\":\"{}\",\"tool_min_radius\":{radius},\"material\":\"{material}\"}}",
        default[0]
    );
    let a = answer(&part("undercut"), &options);
    assert_eq!(a["ok"], true, "{options}: {a}");
    let score = a["analysis"]["score"].as_f64().expect("a score");
    assert!((0.0..100.0).contains(&score), "{score}");
    let undercuts = a["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|f| f["rule_id"] == "MACH-UNDERCUT")
        .count();
    assert_eq!(undercuts, 10);
}
