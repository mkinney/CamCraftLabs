//! **Make mold** for a part with places that must be fixed (CamCraftLabs#1515): the button is grey, the tab
//! and the status say why, and the panel that is kept for an undo says it too.
//! Provenance: our own tests on parts drawn for this repository.

use moldability_plugin::kept::{self, Kept};
use moldability_plugin::make_mold::{self, FIT_RULES, Planned};
use moldability_plugin::{check, options};
use plugin_panel::Cell;
use serde_json::{Value, json};

mod table;
use table::table;

fn step_file(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    let path = format!("{dir}/../../data/mold/solidcraft/{name}.step");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn bodies() -> [String; 1] {
    ["Body1".into()]
}

fn rows(cells: &[(String, Cell)], bind: &str) -> String {
    let rows: Vec<String> = table(cells, bind).into_values().map(|(_, t)| t).collect();
    rows.join(" ")
}

/// The tab Mold stands beside the head: while the part has places that must be fixed, the button is grey
/// and the tab says what is missing.
#[test]
fn a_part_that_must_be_fixed_is_not_ready_for_a_mold() {
    let values = json!({"machine": options::machines().expect("machines")[0].0});
    let s = options::settings(&values).expect("settings");
    let c = check(&step_file("undercut"), &s, &bodies(), &[]).expect("check");
    let mut p = c.panel;
    assert!(p.must() > 0, "the undercut part must be fixed");
    p.complete(values, &s, 1, None);
    assert!(!p.mold_ready);
    let text = rows(&p.cells(), "mold");
    assert!(text.contains("The part has"), "{text}");
    // The say above the tab names it too, not "nothing is missing".
    let say = p.say()[2].join(" ");
    assert!(say.contains("The part has"), "{say}");
}

/// The molds that a script can plan of `part` in `material`, one for each machine, with their panel as the
/// run keeps it.
fn planned(part: &str, material: &str) -> Vec<(Planned, Kept)> {
    let step = step_file(part);
    let machines = options::machines().expect("machines");
    let mut out = Vec::new();
    for (id, _) in &machines {
        let values: Value = json!({"machine": id, "material": material});
        let s = options::settings(&values).expect("settings");
        if let Ok(mut p) = make_mold::plan(&step, &s, Some(id), None, &bodies(), &[]) {
            p.panel.complete(values, &s, 1, Some(&p.made.plan));
            // As the work folder keeps it, for an undo.
            let bytes = serde_json::to_vec(&p.panel).expect("json");
            let kept = kept::parse(&bytes).expect("reads");
            out.push((p, kept));
        }
    }
    out
}

/// After the mold is made and undone the button is grey, and the line above the tab is not empty: it says
/// what is missing. The steps keep the numbers of the plan. The status of the run says it too.
#[test]
fn the_panel_and_the_status_of_a_made_mold_say_what_must_be_fixed() {
    // PS on the machine pim-150a is the run that the review of CamCraftLabs#1535 found.
    let mut all = planned("undercut", mold::material::DEFAULT);
    let review = planned("undercut", "ps");
    let on = |k: &Kept| k.values["machine"] == "pim-150a";
    assert!(review.iter().any(|(p, k)| p.refusal.is_none() && on(k)));
    all.extend(review);
    let made: Vec<_> = all.iter().filter(|(p, _)| p.refusal.is_none()).collect();
    for (p, kept) in made {
        let must = kept.must();
        assert!(must > 0 && !kept.mold_ready);
        let line = format!("The part has {must} to fix.");
        let say = kept.say()[2].join(" ");
        assert!(say.contains(&line), "{say}");
        let block = make_mold::block_mm(&p.made.plan).map(plugin_panel::mm);
        let full: Vec<_> = kept
            .mold
            .lines
            .iter()
            .filter_map(|l| l.why.clone())
            .collect();
        assert!(full.join(" ").contains(&block[0]), "{full:?}");
        let status = make_mold::made(&p.made.plan, must);
        assert_eq!(
            status,
            format!("{} {line}", make_mold::status(&p.made.plan))
        );
    }
}

/// A part with nothing to fix: the status is the plain one. A mold that does not fit its machine is a step
/// to fix, and not one of the part.
#[test]
fn a_mold_that_does_not_fit_is_not_a_place_of_the_part() {
    let all = planned("boss", mold::material::DEFAULT);
    let plan = &all[0].0.made.plan;
    assert_eq!(make_mold::made(plan, 0), make_mold::status(plan));
    let refused = all.iter().find(|(p, _)| p.refusal.is_some());
    let (_, kept) = refused.expect("a machine that the mold does not fit");
    let fit = |x: &&moldability_plugin::steps::Step| FIT_RULES.contains(&x.rule_id.as_str());
    assert!(kept.steps.list.iter().filter(fit).any(|x| x.to_fix));
    assert_eq!(kept.must(), 0);
    assert!(!rows(&kept.cells(), "mold").contains("The part has"));
}

/// The run itself is wasm glue, so its source is held: it completes the panel once with the plan, and no
/// other tab takes the place of that one; its status is the one with the must-fix sentence.
#[test]
fn the_run_keeps_that_panel_and_says_that_status() {
    let source = include_str!("../src/component/make.rs");
    assert!(source.contains(".complete(values.clone(), &s, bodies.len(), plan)"));
    assert!(!source.contains("panel.mold = "));
    assert!(source.contains("make_mold::made(&planned.made.plan, planned.panel.must())"));
}

/// **Make mold** frames the mold after it makes it: the view would stay where the part was, which is now
/// inside the block.
#[test]
fn make_mold_frames_the_mold_after_it_makes_it() {
    let source = include_str!("../src/component/make.rs");
    let made = source.find("for (command, args) in &planned.commands");
    let fit = source.find("run(\"view.fit\"").expect("the view fit");
    assert!(
        fit > made.expect("the commands run"),
        "framed after the commands"
    );
    // Fit frames the selection when there is one: the faces of a finding or a step go first
    // (CamCraftLabs#1546).
    let clear = source.find("run(\"select.set\", &json!({\"items\": []}))");
    let clear = clear.expect("the selection is cleared");
    assert!(made < Some(clear) && clear < fit, "cleared before the fit");
    // Only for a press: a program's call leaves the selection and the view (CamCraftLabs#1678). CI runs
    // both in SolidCraft (sequence-tests/make-mold-*-selection.json).
    let press = source.find("if !quiet::on() {").expect("the guard");
    assert!(
        made < Some(press) && press < clear,
        "framed only for a press"
    );
}
