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

/// The `<optgroup>`s of the page's material list: (label, [(value, text, data-also)]).
type PageGroup = (String, Vec<(String, String, String)>);

fn page_material_groups() -> Vec<PageGroup> {
    let html = include_str!("../web/index.html");
    let start = html
        .find("<select id=\"material\"")
        .expect("index.html has the material list");
    let body = &html[start..start + html[start..].find("</select>").expect("</select>")];
    body.split("<optgroup label=\"")
        .skip(1)
        .map(|g| {
            let (label, rest) = g.split_once('"').expect("a closed label");
            let options = rest
                .split("<option value=\"")
                .skip(1)
                .map(|o| {
                    let (value, rest) = o.split_once('"').expect("a closed value");
                    let also = rest
                        .split_once("data-also=\"")
                        .and_then(|(_, a)| a.split_once('"'))
                        .map(|(a, _)| a.to_string())
                        .unwrap_or_default();
                    let text = rest
                        .split_once('>')
                        .and_then(|(_, t)| t.split_once("</option>"))
                        .map(|(t, _)| t.to_string())
                        .expect("an option text");
                    (value.to_string(), text, also)
                })
                .collect();
            (label.to_string(), options)
        })
        .collect()
}

/// CamCraftLabs#289: the page's material list is the list of materials.json, the same as the
/// CLI's and MCP's: the groups in order, the ids in order, the names (the default marked) and the
/// search words. Every id is accepted by the web entry point.
#[test]
fn the_page_material_list_is_the_list_of_the_data() {
    let page = page_material_groups();
    let list = machinability::material_list::list().expect("list");
    let mut want: Vec<PageGroup> = Vec::new();
    for e in &list {
        if want.last().map(|g| g.0.as_str()) != Some(e.group.as_str()) {
            want.push((e.group.clone(), Vec::new()));
        }
        let text = if e.default {
            format!("{} (default)", e.material.name)
        } else {
            e.material.name.clone()
        };
        if let Some(g) = want.last_mut() {
            g.1.push((e.id.clone(), text, e.material.also.join(", ")));
        }
    }
    assert_eq!(page, want);
    let labels: Vec<&str> = page.iter().map(|g| g.0.as_str()).collect();
    assert_eq!(labels, machinability::material_list::GROUPS);
    for e in &list {
        machinability::material::lookup(&e.id).unwrap_or_else(|err| panic!("{err}"));
    }
    // one new material through the web entry point: a note, and no points for it
    let a = answer(&part("undercut"), "{\"material\":\"plywood\"}");
    assert_eq!(a["ok"], true, "{a}");
    assert_eq!(a["analysis"]["material"], "plywood");
    assert_eq!(a["analysis"]["material_factor"], 1.0);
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

/// The text of each `<option>` of `<select id="{id}">`, by its value.
fn option_texts(id: &str) -> Vec<(String, String)> {
    let html = include_str!("../web/index.html");
    let start = html
        .find(&format!("<select id=\"{id}\""))
        .expect("the select");
    let body = &html[start..start + html[start..].find("</select>").expect("</select>")];
    body.split("<option value=\"")
        .skip(1)
        .map(|opt| {
            let (value, rest) = opt.split_once('"').expect("a closed value");
            let text = rest.split_once('>').expect(">").1;
            let text = text.split("</option>").next().expect("text");
            (value.to_string(), text.to_string())
        })
        .collect()
}

/// CamCraftLabs#292: the page's "Required surface finish" list has each Ra choice of finish.json
/// with its µin value and what it means, the standard one is the default, its help gives Ra in
/// one line and each typical use, and every choice is taken by the checker with the same findings
/// as the CLI and MCP setting of that value.
#[test]
fn every_finish_choice_of_the_page_says_what_it_means_and_is_accepted() {
    let grades = machinability::finish::grades().expect("finish.json");
    let options = option_texts("finish");
    assert_eq!(options.len(), grades.len(), "{options:?}");
    assert_eq!(page_select("finish").1, ["standard"], "the default choice");
    let html = include_str!("../web/index.html");
    let help = html
        .split("<p id=\"finish-help\" class=\"hint\">")
        .nth(1)
        .and_then(|h| h.split("</p>").next())
        .expect("the finish help");
    let table = machinability::finish::table().expect("finish.json");
    assert!(help.starts_with(&table.ra), "{help}");
    let text = part("deep_hole");
    for ((value, shown), g) in options.iter().zip(&grades) {
        assert!(
            shown.starts_with(&format!("Ra {} µm ({} µin)", g.ra_um, g.ra_uin)),
            "{shown}"
        );
        assert!(
            shown.ends_with(&g.like),
            "{shown} does not end with: {}",
            g.like
        );
        assert!(
            help.contains(&format!("{}: {}.", g.ra_um, g.use_)),
            "use of {}",
            g.ra_um
        );
        let ra = machinability::finish::parse(value).expect("the value reads");
        assert!((ra - g.ra_um).abs() < 1e-9, "{value}");
        let a = answer(
            &text,
            &format!("{{\"finish\":\"{value}\",\"material\":\"steel-1018\"}}"),
        );
        assert_eq!(a["ok"], true, "finish \"{value}\" refused: {a}");
        let page: Vec<String> = a["analysis"]["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter(|f| f["rule_id"] == "MACH-FINISH")
            .map(|f| f["what"].as_str().unwrap_or("").to_string())
            .collect();
        let s = machinability::mcp::settings_from(
            &serde_json::json!({ "finish": value, "material": "steel-1018" }),
        )
        .expect("MCP settings");
        let brep = machinability_web::step::read(&text).expect("the part reads");
        let cli: Vec<String> = machinability::analyze("example.step", &brep, &s)
            .expect("analysis")
            .report
            .findings
            .iter()
            .filter(|f| f.rule_id == "MACH-FINISH")
            .map(|f| f.what.clone())
            .collect();
        assert_eq!(page, cli, "finish {value}");
        let want = match value.as_str() {
            "6.3" | "standard" => 0,
            "1.6" | "0.8" => 1,
            _ => 2, // the bore and the flat faces of deep_hole
        };
        assert_eq!(page.len(), want, "finish {value}: {page:?}");
    }
    let bad = answer(&text, "{\"finish\":\"shiny\"}");
    assert_eq!(bad["ok"], false);
    assert!(
        bad["error"]
            .as_str()
            .unwrap_or("")
            .contains("finish 'shiny'"),
        "{bad}"
    );
}

/// CamCraftLabs#290: the page's Coolant list sits next to Material, defaults to flood, and every
/// value it can send is accepted; stainless steel on a dry machine gets MACH-COOLANT.
#[test]
fn every_coolant_choice_of_the_page_is_accepted() {
    let html = include_str!("../web/index.html");
    let (choices, default) = page_select("coolant");
    assert_eq!(choices, ["flood", "mist", "air", "none"]);
    assert_eq!(default, ["flood"]);
    let material_at = html.find("<select id=\"material\"").expect("material");
    let coolant_at = html.find("<select id=\"coolant\"").expect("coolant");
    let radius_at = html.find("<input id=\"radius\"").expect("radius");
    assert!(
        material_at < coolant_at && coolant_at < radius_at,
        "next to Material"
    );
    let text = part("deep_hole");
    for c in &choices {
        let a = answer(
            &text,
            &format!("{{\"material\":\"stainless-304\",\"coolant\":\"{c}\"}}"),
        );
        assert_eq!(a["ok"], true, "coolant \"{c}\" refused: {a}");
        assert_eq!(a["analysis"]["coolant"], c.as_str());
        let raised = a["analysis"]["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|f| f["rule_id"] == "MACH-COOLANT");
        assert_eq!(raised, c != "flood", "{c}");
    }
    let bad = answer(&text, "{\"coolant\":\"oil\"}");
    assert_eq!(bad["ok"], false);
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
    let (_, mut chosen) = page_select("material");
    assert_eq!(chosen, [machinability::material::DEFAULT]);
    let material = chosen.remove(0);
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

/// CamCraftLabs#1296: the page's answer has another way to make the part, in sentences, and takes
/// the machines that are there and a first try; a part that is right to mill has none.
#[test]
fn the_page_says_another_way_to_make_the_part() {
    let ways = |name: &str, options: &str| -> Vec<String> {
        let a = answer(&part(name), options);
        assert_eq!(a["ok"], true, "{a}");
        assert_eq!(a["other_ways"]["heading"], "Another way to make it");
        let list = a["other_ways"]["ways"].as_array().expect("ways");
        let text = |w: &Value| format!("{} {}", w["what"], w["rest"]);
        list.iter().map(text).collect()
    };
    let leaf = ways("../other-ways/hinge_leaf", "");
    assert_eq!(leaf.len(), 1, "{leaf:?}");
    assert!(leaf[0].contains("3.0 x 40.0 x 84.8 mm") && leaf[0].contains("springs back"));
    let own = r#"{"own":["lathe"],"prototype":true}"#;
    let own = ways("../other-ways/hinge_leaf", own);
    assert!(own[0].contains("a shop can do it"), "{own:?}");
    assert!(ways("clean", "").is_empty());
    let bad = answer(&part("clean"), r#"{"own":["anvil"]}"#);
    let error = bad["error"].as_str().unwrap_or_default();
    assert!(error.contains("'anvil'"), "{bad}");
}
