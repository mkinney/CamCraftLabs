//! A button that offers a corner relief relieves something, and as many corners as its text says
//! (CamCraftLabs#1498): each row of the sharp corners is asked as a press on it asks.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability::fix::Pick;
use machinability::relief::{self, Options, Shape};
use machinability_plugin::fix::row_pick;
use machinability_plugin::list::{FIXABLE, Saved};
use machinability_plugin::steps::Way;
use machinability_plugin::ways::{self, DIAGONAL, ROUND, SIDE};
use machinability_plugin::{Rated, fixarea, on, relieve};

/// The parts with sharp corners: whose reliefs stand in each other's way, or have no room at all.
const PARTS: [(&str, f64); 4] = [
    ("other-ways/gusset_pocket", 3.0),
    ("parts/sharp_corner", 6.0),
    ("solidcraft/machinability_demo", 3.0),
    ("solidcraft/slot_plate", 1.0),
];

fn text(name: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn settings(tool: f64) -> Settings {
    Settings {
        tool_min_radius: tool,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

fn rated(name: &str, tool: f64) -> Rated {
    let bodies = ["Body1".to_string()];
    machinability_plugin::rate(&text(name), &settings(tool), &bodies, &[]).expect("rate")
}

/// How many corners a press on the relief `shape` of the row `pick` cuts: none when it is refused.
fn pressed(r: &Rated, tool: f64, pick: &Pick, shape: Shape) -> usize {
    let s = settings(tool);
    let plan = relief::plan(&r.brep, &r.analysis, pick, &Options::new(shape), &s);
    let Ok(mut plan) = plan else { return 0 };
    relieve::cap(&mut plan);
    plan.reliefs.len()
}

/// The number that a way's text has before "corners" or "places".
fn promised(way: &Way) -> usize {
    let words: Vec<&str> = way.text[0].split_whitespace().collect();
    let at = words.windows(2).rfind(|w| w[1].starts_with("place"));
    at.and_then(|w| w[0].parse().ok())
        .unwrap_or_else(|| panic!("no number of places: {way:?}"))
}

#[test]
fn a_relief_is_offered_where_its_press_cuts_and_with_its_count() {
    let (mut offered, mut fewer, mut none) = (0, 0, 0);
    for (name, tool) in PARTS {
        let r = rated(name, tool);
        let m = &r.model;
        let on = m.on.as_ref().expect("on");
        let Some(rule) = m.rules.iter().find(|x| x.rule_id == FIXABLE) else {
            panic!("{name}: no sharp corner");
        };
        let mut rows = vec![(rule.id.clone(), rule.count)];
        for p in &rule.problems {
            rows.push((p.id.clone(), p.count));
            rows.extend(p.places.iter().take(20).map(|x| (x.id.clone(), 1)));
        }
        for (row, corners) in rows {
            let pick = row_pick(&row, false, Some(m)).expect("a corner row");
            for (entry, shape) in [(DIAGONAL, Shape::Diagonal), (SIDE, Shape::Side)] {
                let cut = pressed(&r, tool, &pick, shape);
                let way = on.ways(&row).iter().find(|w| w.entry == entry);
                let said = way.map_or(0, promised);
                // A text may leave a relief out that a press would cut; it never offers one that a press
                // does not cut.
                if way.is_some() {
                    assert_eq!(said, cut, "{name} {row} {entry}: {way:?}");
                    offered += 1;
                    fewer += usize::from(cut < corners);
                } else {
                    none += 1;
                }
            }
        }
    }
    println!("offered {offered}, fewer than the corners {fewer}, not offered {none}");
    assert!(offered > 0 && fewer > 0 && none > 0);
}

/// The tab Fix and the tab All promise the same for the same rule, with one body and with two.
#[test]
fn both_tabs_have_the_same_ways() {
    for bodies in [1, 2] {
        let names: Vec<String> = (1..=bodies).map(|n| format!("Body{n}")).collect();
        for (name, tool) in PARTS {
            let r = machinability_plugin::rate(&text(name), &settings(tool), &names, &[]);
            let m = r.expect("rate").model;
            let on = m.on.as_ref().expect("on");
            assert_eq!(on.bodies, bodies);
            for step in &m.steps.as_ref().expect("steps").list {
                assert_eq!(step.ways, on.ways(&step.row), "{name}: {}", step.rule_id);
                let round = step.ways.iter().any(|w| w.entry == ROUND);
                assert!(bodies == 1 || !round, "{name}: rounds take one body");
            }
        }
    }
}

/// **Fix chosen** takes the way that the text shows first, and a click on another way takes that.
#[test]
fn a_click_on_another_way_makes_the_button_take_it() {
    let m = rated("solidcraft/machinability_demo", 3.0).model;
    let rule = m.rules.iter().find(|x| x.rule_id == FIXABLE);
    let mut saved = Saved::new(m.clone(), "");
    saved.chosen = Some(rule.expect("sharp corners").id.clone());
    let all = m.on.as_ref().expect("on");
    let all = all.ways(saved.chosen.as_deref().expect("row")).to_vec();
    assert!(all.len() > 1, "{all:?}");
    for (k, way) in all.iter().enumerate() {
        assert_eq!(ways::picked(&ways::row(k)), Some(k));
        saved.way = k;
        assert_eq!(ways::chosen(&saved), Some(way));
        let said = fixarea::chosen(&saved);
        let taken = format!("Fix chosen: {}", way.text.join(" "));
        assert!(said.contains(&taken), "{taken}: {said:?}");
        assert!(on::entries(&saved).contains(&"fix-row"));
        // Each other way is a row to click.
        for (j, _) in all.iter().enumerate().filter(|(j, _)| *j != k) {
            let row = ways::row(j);
            assert!(fixarea::items(&saved).iter().any(|i| i.id == row));
        }
    }
}
