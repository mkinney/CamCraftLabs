//! What every recipe's page and panel must have, whatever the recipe: the dangers first, whether it
//! was made for real, no text missing, only sources that are on record, and nothing loaded from the
//! network. CamCraftLabs#1297.

use serde_json::{Value, json};
use shop_recipes_plugin::thing::{Plan, Thing};
use shop_recipes_plugin::{page, panel, things};

/// Each recipe with form values that reach all its texts: its own cases.
fn plans() -> Vec<(&'static Thing, Plan)> {
    let cases: Value =
        serde_json::from_str(include_str!("../ci/design-cases.json")).expect("cases");
    let hinge = things::find("hinge").expect("the hinge");
    let mut out = Vec::new();
    for c in cases.as_array().expect("a list") {
        out.push((hinge, (hinge.plan)(&c["form"]).expect("a plan")));
    }
    out
}

fn checked() -> Vec<String> {
    vec!["a checked line".to_string()]
}

#[test]
fn every_recipe_has_a_case() {
    let seen: Vec<&str> = plans().iter().map(|(t, _)| t.id).collect();
    for thing in things::ALL {
        assert!(seen.contains(&thing.id), "{} has no case here", thing.id);
    }
}

#[test]
fn what_can_hurt_somebody_stands_before_the_first_size_and_step() {
    for (thing, plan) in plans() {
        let html = page::html(thing, &plan.recipe, &checked());
        let at = |words: &str| html.find(words).unwrap_or_else(|| panic!("no {words}"));
        assert!(!plan.recipe.dangers.is_empty());
        assert!(at("What can hurt you") < at("<table>"));
        assert!(at("What can hurt you") < at("How to make it"));
        assert!(plan.recipe.dangers[0].contains("fall on a person"));
        assert!(!plan.recipe.made.is_empty(), "made for real, or not");
        let lines = panel::lines(thing, &plan.recipe, &checked());
        assert!(lines[2].contains("What can hurt you"), "{}", lines[2]);
    }
}

#[test]
fn no_text_is_missing_and_no_placeholder_is_left() {
    for (thing, plan) in plans() {
        let lines = panel::lines(thing, &plan.recipe, &checked());
        let captions = plan.recipe.pictures.iter().map(|p| p.caption.clone());
        for line in lines.into_iter().chain(captions) {
            // A missing text shows as its key.
            let first = line.trim_start_matches("- ").to_string();
            assert!(!first.starts_with(&format!("{}.", thing.id)), "{line}");
            assert!(!line.contains(": hinge."), "{line}");
            assert!(!line.contains(['{', '}']), "{line}");
            assert!(!line.contains("NaN") && !line.contains("inf "), "{line}");
        }
    }
}

#[test]
fn the_page_loads_nothing_and_its_pictures_are_well_formed() {
    for (thing, plan) in plans() {
        let html = page::html(thing, &plan.recipe, &checked());
        for bad in ["<script", "src=", "@import", "url(", "NaN", "inf\""] {
            assert!(!html.contains(bad), "{bad}");
        }
        assert!(plan.recipe.pictures.len() >= 2);
        for p in &plan.recipe.pictures {
            assert_eq!(p.svg.matches("<svg").count(), 1);
            assert!(p.svg.trim_end().ends_with("</svg>"));
            // Nothing wider than the page, 190 mm between its margins.
            let width = p
                .svg
                .split("width=\"")
                .nth(1)
                .and_then(|w| w.split("mm\"").next());
            let width: f64 = width.and_then(|w| w.parse().ok()).expect("a width in mm");
            assert!(width <= 190.0, "{width}");
        }
    }
}

#[test]
fn every_source_is_on_record_and_used() {
    for thing in things::ALL {
        let record: Value = serde_json::from_str(thing.sources).expect("sources.json");
        let mut used = Vec::new();
        for (_, plan) in plans().iter().filter(|(t, _)| t.id == thing.id) {
            assert!(!plan.recipe.sources.is_empty());
            assert_eq!(
                page::sources(thing, &plan.recipe.sources).len(),
                plan.recipe.sources.len(),
                "a source is not in sources.json"
            );
            used.extend(plan.recipe.sources.clone());
        }
        for (id, s) in record.as_object().expect("an object") {
            assert!(used.contains(&id.as_str()), "{id} is used nowhere");
            assert!(s["url"].as_str().is_some_and(|u| u.starts_with("https://")));
            assert!(s["text"].as_str().is_some_and(|x| x.len() > 40));
        }
    }
}

#[test]
fn text_from_a_form_cannot_become_part_of_the_page() {
    assert_eq!(
        shop_recipes_plugin::svg::escape("<b onclick=\"x\">&"),
        "&lt;b onclick=&quot;x&quot;&gt;&amp;"
    );
}

#[test]
fn a_field_that_the_form_does_not_have_is_named() {
    let hinge = things::find("hinge").expect("the hinge");
    let unknown = hinge.unknown(&json!({"length": "60 mm", "lenght": "60 mm", "way": "milled"}));
    assert_eq!(unknown, ["lenght", "way"]);
}
