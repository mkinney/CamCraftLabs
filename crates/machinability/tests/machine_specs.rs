//! Machine limits from the machine spec facts (CamCraftLabs#572), with the Tormach 770MX facts of
//! machines/tormach-770mx.toml: the travel and spindle speed of a picked machine are used and
//! cited with their manual page; without a pick the rating is unchanged.

mod common;

use common::data;
use machinability::analysis::Analysis;
use machinability::rules::{HitSpec, hit, rules};
use machinability::specs::{self, SPINDLE_RULE};
use machinability::{Settings, analyze_file};
use serde_json::json;

const ID: &str = "tormach-770mx";

fn spec() -> specs::Spec {
    specs::find(ID)
        .expect("specs")
        .expect("the 770MX has specs")
}

fn picked(s: Settings) -> Settings {
    let mut s = s;
    assert!(specs::pick(&mut s, ID).expect("pick"));
    s
}

fn run(s: &Settings) -> Analysis {
    let a = analyze_file(&data("parts/clean.brep.json"), s).expect("analyze");
    for f in &a.report.findings {
        f.validate().expect("complete finding");
    }
    a
}

fn of<'a>(a: &'a Analysis, rule: &str) -> Vec<&'a findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

/// Room enough on Z that the clean part (20 x 40 x 60 mm) does not near the travel.
fn roomy(material: &str) -> Settings {
    Settings {
        material: material.into(),
        workholding_height: Some(40.0),
        tool_length: Some(40.0),
        ..Settings::default()
    }
}

#[test]
fn the_770mx_is_the_machine_with_specs_and_its_facts_carry_their_page() {
    let all = specs::all().expect("specs");
    let ids: Vec<&str> = all.iter().map(|m| m.id.as_str()).collect();
    // the generic LinuxCNC mill is CamCraft's own numbers, not a manual: no specs
    assert_eq!(ids, [ID]);
    let m = spec();
    assert_eq!(m.name, "Tormach 770MX");
    assert_eq!(m.travel_mm(), [355.6, 190.5, 336.55]);
    for f in &m.travel {
        assert_eq!((f.unit.as_str(), f.page), ("mm", 33), "{f:?}");
        assert!(f.source.contains("UM10587 0626A p. 33"), "{f:?}");
    }
    let top = m.max_rpm.clone().expect("top speed");
    assert_eq!((top.value, top.page), (10000.0, 33));
    let low = m.min_rpm.clone().expect("lowest speed");
    assert_eq!((low.value, low.page), (175.0, 32));
    // what the files do not carry is said, not guessed
    for gap in ["spindle taper", "longest tool", "largest tool diameter"] {
        assert!(m.missing.iter().any(|x| x == gap), "{:?}", m.missing);
    }
    assert_eq!(specs::find("TORMACH-770MX.mch").expect("find"), Some(m));
    assert_eq!(specs::find("linuxcnc-3axis").expect("find"), None);
}

#[test]
fn every_machine_with_specs_is_in_the_machine_list_with_the_same_travel() {
    for m in specs::all().expect("specs") {
        let listed = machinability::machines::lookup(&m.id).expect("in machines.json");
        for k in 0..3 {
            assert!(
                (listed.travel_mm[k] - m.travel_mm()[k]).abs() < 1e-9,
                "{}: {:?} against {:?}",
                m.id,
                listed.travel_mm,
                m.travel_mm()
            );
        }
    }
}

#[test]
fn within_the_limits_there_is_no_limit_finding_and_the_limits_are_reported() {
    // steel at 600 sfm: a 6 mm tool wants about 9700 rpm, under the 770MX's 10000
    let a = run(&picked(roomy("steel-1045")));
    for rule in [SPINDLE_RULE, "MACH-TRAVEL", "MACH-NEAR-TRAVEL"] {
        assert!(of(&a, rule).is_empty(), "{rule}: {:?}", of(&a, rule));
    }
    assert_eq!(a.machine, Some(spec()));
    assert!(
        a.checks
            .contains(&"smallest tool needs more spindle speed than the machine has".into()),
        "{:?}",
        a.checks
    );
    let v = serde_json::to_value(&a).expect("json");
    assert_eq!(v["machine"]["travel"][0]["page"], 33);
}

#[test]
fn a_tool_that_wants_more_than_the_top_speed_gets_a_finding_that_cites_page_33() {
    // aluminium at 1600 sfm: a 6 mm tool wants about 25900 rpm
    let a = run(&picked(roomy("aluminum-6061")));
    let found = of(&a, "MACH-SPINDLE-SPEED");
    assert_eq!(found.len(), 1, "{found:?}");
    let f = found[0];
    assert_eq!(f.why.limit.as_deref(), Some("10000 rpm"));
    assert_eq!(f.why.measured.as_deref(), Some("25872 rpm"));
    assert_eq!(f.why.source.page, Some(33));
    let doc = f.why.source.document.as_deref().unwrap_or("");
    assert!(
        doc.contains("machines/tormach-770mx.toml spindle.max_rpm") && doc.contains("UM10587"),
        "{doc}"
    );
    assert!(
        f.why
            .text
            .contains("Machine limit: Tormach 770MX spindle.max_rpm 10000 rpm")
    );
    assert!(f.why.text.contains("39 %"), "{}", f.why.text);
    // a larger smallest tool needs fewer rpm: a 20 mm tool wants about 7800 rpm
    let big = Settings {
        tool_min_radius: 10.0,
        ..picked(roomy("aluminum-6061"))
    };
    assert!(of(&run(&big), SPINDLE_RULE).is_empty());
}

#[test]
fn a_part_near_the_travel_names_the_travel_fact_with_its_page() {
    let s = Settings {
        workholding_height: Some(150.0),
        tool_length: Some(120.0),
        ..picked(Settings::default())
    };
    let a = run(&s);
    let near = of(&a, "MACH-NEAR-TRAVEL");
    assert!(!near.is_empty(), "the Z room is nearly used");
    for f in near {
        assert!(
            f.why
                .text
                .contains("Machine limit: Tormach 770MX travel.z 336.55 mm")
                && f.why.text.contains("UM10587 0626A p. 33"),
            "{}",
            f.why.text
        );
        // the rule keeps its books as the source
        assert!(
            f.why
                .source
                .document
                .as_deref()
                .unwrap_or("")
                .contains("Fitzpatrick")
        );
    }
}

#[test]
fn a_part_past_the_travel_cites_the_travel_facts() {
    let r = rules().expect("rules");
    let mut hits = vec![hit(
        &r,
        HitSpec {
            rule: "MACH-TRAVEL",
            severity: None,
            what: "part does not fit".into(),
            detail: "whole part".into(),
            measure: None,
            extra: String::new(),
            faces: Vec::new(),
            at: [0.0; 3],
        },
    )];
    let m = spec();
    specs::cite(&mut hits, &m);
    let f = &hits[0].finding;
    assert_eq!(f.why.source.page, Some(33));
    assert!(
        f.why
            .source
            .document
            .as_deref()
            .unwrap_or("")
            .starts_with("Tormach 770MX machine facts, machines/tormach-770mx.toml travel.x"),
        "{:?}",
        f.why.source
    );
    for axis in [
        "travel.x 355.6 mm",
        "travel.y 190.5 mm",
        "travel.z 336.55 mm",
    ] {
        assert!(f.why.text.contains(axis), "{axis}: {}", f.why.text);
    }
    f.validate().expect("complete finding");
}

#[test]
fn the_spec_travel_wins_over_a_travel_given_with_it() {
    let s = Settings {
        travel: Some([1000.0, 1000.0, 1000.0]),
        machine: Some(ID.into()),
        ..roomy("steel-1045")
    };
    let a = run(&s);
    assert_eq!(a.envelope.map(|e| e.travel), Some(spec().travel_mm()));
}

#[test]
fn without_a_pick_the_rating_is_unchanged() {
    // the same travel typed in: no spec, no spindle check, no citation, no machine in the JSON
    let typed = Settings {
        travel: Some(spec().travel_mm()),
        ..Settings::default()
    };
    let a = run(&typed);
    assert!(of(&a, SPINDLE_RULE).is_empty());
    assert_eq!(a.machine, None);
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| !f.why.text.contains("Machine limit"))
    );
    assert!(
        serde_json::to_value(&a)
            .expect("json")
            .get("machine")
            .is_none()
    );
    assert!(
        !a.checks
            .contains(&"smallest tool needs more spindle speed than the machine has".into())
    );
    // a machine without specs keeps none
    let mut s = Settings::default();
    assert!(!specs::pick(&mut s, "makera-z1").expect("pick"));
    assert_eq!(s.machine, None);
    // a spec id that is not known is refused before the checks run
    let bad = Settings {
        machine: Some("no-such-mill".into()),
        ..Settings::default()
    };
    let e = analyze_file(&data("parts/clean.brep.json"), &bad).expect_err("unknown");
    assert!(e.contains("no machine specs") && e.contains(ID), "{e}");
}

#[test]
fn the_cli_and_mcp_pick_the_specs_and_list_them() {
    let s = machinability::mcp::settings_from(&json!({"machine": ID})).expect("settings");
    assert_eq!(s.machine.as_deref(), Some(ID));
    let s = machinability::mcp::settings_from(&json!({"machine": "makera-z1"})).expect("settings");
    assert_eq!(s.machine, None);
    let all = machinability::machines::all().expect("machines");
    let v = specs::listed(&all).expect("listed");
    let list = v.as_array().expect("array");
    let with: Vec<&str> = list
        .iter()
        .filter(|m| m["has_specs"] == true)
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert_eq!(with, [ID]);
    let m = list.iter().find(|m| m["id"] == ID).expect("770MX");
    assert_eq!(m["specs"]["max_rpm"]["page"], 33);
    assert!(
        list.iter()
            .find(|m| m["id"] == "makera-z1")
            .expect("z1")
            .get("specs")
            .is_none()
    );
}
