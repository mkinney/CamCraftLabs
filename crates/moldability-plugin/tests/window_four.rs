//! What the fourth window test found (CamCraftLabs#1546): saved settings stay when the ribbon opens the
//! form, a mold that does not fit is said before the press, and the way to a machine is named.
//! Provenance: our own tests on parts drawn for this repository; what a press in the ribbon opens is
//! SolidCraft's `docs/plugins.md`, "Buttons that run without a dialog" (Apache-2.0), v0.75.0.

use moldability_plugin::kept::Kept;
use moldability_plugin::make_mold::{self, FIT_RULES};
use moldability_plugin::manifest::{RIBBON_LABEL, RIBBON_TAB, manifest};
use moldability_plugin::text::t;
use moldability_plugin::{check, options};
use serde_json::{Value, json};

fn step_file(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    let path = format!("{dir}/../../data/mold/solidcraft/{name}.step");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn bodies() -> [String; 1] {
    ["Body1".into()]
}

/// The panel of `part` after **Check part** with the settings `values`, as the run completes it.
fn checked(part: &str, values: &Value) -> Kept {
    let s = options::settings(values).expect("settings");
    let mut c = check(&step_file(part), &s, &bodies(), &[]).expect("check");
    c.complete(values.clone(), &s, &[], &bodies(), 1);
    c.panel
}

/// SolidCraft opens an entry's own form with the defaults, and Run then saves those. So no button or menu
/// row outside the panel may open the form of the check: the one in the ribbon runs `settings`, which
/// has no form of its own and opens that of the check with what is saved.
#[test]
fn the_ribbon_opens_the_form_with_the_saved_settings() {
    let m = manifest("1.2.3").expect("manifest");
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let of = |name: &str| entries.iter().find(|e| e["name"] == name).expect("entry");
    assert!(of("check").get("slots").is_none(), "{}", of("check"));
    let settings = of("settings");
    assert_eq!(
        settings["slots"],
        json!([{"kind": "ribbon", "name": RIBBON_TAB, "label": RIBBON_LABEL}])
    );
    assert_eq!(settings["input_schema"]["x-solidcraft-dialog"], false);
    assert_eq!(settings["input_schema"]["properties"], json!({}));
    // The title of the form says what it is (CamCraftLabs#1505).
    assert_eq!(of("check")["input_schema"]["title"], "Settings");
    // SolidCraft leaves an entry without a slot that the panel names out of its menus.
    let ui = m["runtime"]["ui"].to_string();
    assert!(ui.contains("\"entry\":\"check\""), "{ui}");
    let glue = include_str!("../src/component.rs");
    let body = glue.split("\nfn settings()").nth(1).expect("settings");
    let body = body.split("\n}\n").next().expect("its end");
    let (read, open) = (
        body.find("stored(\"settings\")"),
        body.find("forms::open(\"check\", &values"),
    );
    assert!(read.expect("reads") < open.expect("opens"), "{body}");
}

/// For each machine: when the press would make no mold, the check says so first, with a grey button.
#[test]
fn a_mold_that_does_not_fit_is_said_before_the_press() {
    let (mut misfits, mut fits) = (0, 0);
    for (id, _) in options::machines().expect("machines") {
        let values = json!({"machine": id});
        let s = options::settings(&values).expect("settings");
        let press = make_mold::plan(&step_file("clean"), &s, Some(&id), None, &bodies(), &[]);
        let panel = checked("clean", &values);
        let works = press.as_ref().is_ok_and(|p| p.refusal.is_none());
        assert_eq!(panel.mold_ready, works, "{id}");
        assert_eq!(panel.on().contains(&"make-mold"), works, "{id}");
        let say = panel.say()[2].join(" ");
        assert_eq!(say.contains(t("mold.ready")), works, "{id}: {say}");
        let Some(refusal) = press.ok().and_then(|p| p.refusal) else {
            fits += usize::from(works);
            continue;
        };
        misfits += 1;
        assert!(say.contains("does not go with your machine"), "{id}: {say}");
        assert!(say.contains("Settings"), "{id}: {say}");
        // The whole reason, with its numbers, opens on a click.
        let whole = panel
            .mold
            .lines
            .iter()
            .any(|l| l.why == Some(refusal.clone()));
        assert!(whole, "{id}: {refusal}");
    }
    assert!(misfits > 0 && fits > 0, "{misfits} {fits}");
}

/// The machine of the window test.
#[test]
fn the_morgan_press_is_refused_before_the_press() {
    let panel = checked(
        "clean",
        &json!({"machine": "morgan-g100t", "material": "pp"}),
    );
    assert!(!panel.mold_ready);
    // The steps of the part do not change: the part itself has nothing to fix.
    let fit = |x: &&moldability_plugin::steps::Step| FIT_RULES.contains(&x.rule_id.as_str());
    assert_eq!(panel.steps.list.iter().filter(fit).count(), 0);
}

/// MOLD-SHOT refuses in both directions, and each has its own reason: a part that is too small for the
/// machine must not send the reader to a larger one. Both tabs with the short reason, Mold and Fix, on
/// one machine with a small and a large part.
#[test]
fn a_shot_that_is_too_small_does_not_say_that_it_is_too_much() {
    let small = "the machine is too big for so little plastic.";
    let large = "the machine can't push in this amount.";
    let machine = "morgan-g100t";
    let values = json!({"machine": machine});
    let s = options::settings(&values).expect("settings");
    for (part, direction, right, wrong) in [
        ("clean", "below the", small, large),
        ("fluted_cup", "above the", large, small),
    ] {
        let press = make_mold::plan(&step_file(part), &s, Some(machine), None, &bodies(), &[]);
        let press = press.expect("a plan");
        let refusal = press.refusal.expect("refused");
        assert!(refusal.contains("(MOLD-SHOT)"), "{part}: {refusal}");
        assert!(refusal.contains(direction), "{part}: {refusal}");
        let steps = &press.panel.steps.list;
        let shot = steps.iter().find(|x| x.rule_id == "MOLD-SHOT");
        assert_eq!(shot.expect("a step").short, right, "{part}");
        let mold = checked(part, &values).say()[2].join(" ");
        assert!(mold.contains(right), "{part}: {mold}");
        assert!(!mold.contains(wrong), "{part}: {mold}");
    }
}

/// A refusal that is not about the machine comes from the planner, which the command line has too: the
/// tab shows it without the words of that command.
#[test]
fn a_refusal_of_the_planner_has_no_command_line_words() {
    let values = json!({"machine": "pim-150a", "material": "pp", "gate": "tunnel"});
    let s = options::settings(&values).expect("settings");
    let (machine, gate) = (options::machine(&values), options::gate(&values));
    let press = make_mold::plan(&step_file("clean"), &s, machine, gate, &bodies(), &[]);
    assert!(press.is_err(), "the part has no wall for the tunnel gate");
    let panel = checked("clean", &values);
    assert!(!panel.mold_ready);
    let say = panel.say()[2].join(" ");
    assert!(say.contains("use edge, fan or tab"), "{say}");
    assert!(!say.contains("--") && !say.contains("mold make"), "{say}");
}

/// A casting takes no machine, and its mold is planned before the press too.
#[test]
fn a_casting_that_can_be_made_stays_ready() {
    let values = json!({"process": "gravity-permanent", "material": "aluminium-a356"});
    let s = options::settings(&values).expect("settings");
    let press = make_mold::plan(&step_file("clean"), &s, None, None, &bodies(), &[]);
    assert_eq!(press.expect("a plan").refusal, None);
    assert!(checked("clean", &values).mold_ready);
}

/// Every run that draws a check completes it with that plan.
#[test]
fn the_check_and_the_fixes_ask_for_the_plan() {
    for glue in [
        include_str!("../src/component.rs"),
        include_str!("../src/component/apply.rs"),
    ] {
        assert!(glue.contains(".complete(") && !glue.contains("panel.complete("));
    }
}

/// Where the button is grey the way out stands, and the list of machines says what it costs.
#[test]
fn without_a_machine_the_way_to_settings_is_named() {
    let say = checked("clean", &json!({})).say()[2].join(" ");
    assert!(say.contains("Press Settings"), "{say}");
    let list = options::machines().expect("machines");
    let grey = |title: &str| title.contains("Make mold stays grey");
    let s = options::settings(&json!({})).expect("settings");
    for (id, title) in &list {
        let no_seat = make_mold::no_seat(&s, Some(id)).is_some();
        assert_eq!(grey(title), no_seat, "{id}: {title}");
    }
    assert_eq!(list.iter().filter(|(_, x)| grey(x)).count(), 13 + 4);
}
