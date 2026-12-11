//! The plugin's analysis path (STEP text read by the web page's reader, then the shared checks)
//! gives the CLI's findings on every test part of data/machinability/expected.json: the parts
//! as SolidCraft exports them (data/machinability/solidcraft/, read by the CLI's OpenCascade
//! reader into `<part>.brep.json`) and the parts of the STEP script (data/machinability/parts/).
//! The same comparison through SolidCraft headless runs in CI (.github/workflows/
//! machinability-plugin.yml), over designs made from every part's SolidCraft script.

use machinability::brep::Brep;
use machinability::{Settings, analyze};
use serde_json::Value;
use std::collections::BTreeMap;

fn data(rel: &str) -> String {
    format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(data(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn expected() -> Value {
    serde_json::from_str(&read("expected.json")).expect("expected.json")
}

fn parts() -> Vec<String> {
    let mut names: Vec<String> = expected()["parts"]
        .as_object()
        .expect("parts")
        .keys()
        .cloned()
        .collect();
    names.sort();
    names
}

/// The default settings, but the six sides for loft_overhang: from the top only, the coarse
/// stored OpenCascade mesh of its face 7 makes the CLI call part of that face unreachable (see
/// loft_overhang_from_the_top_differs_only_by_the_coarse_stored_mesh_of_face_7 in
/// crates/machinability-web/tests/parts.rs).
fn settings(name: &str) -> Settings {
    if name == "loft_overhang" {
        Settings {
            directions: machinability::settings::six_axes(),
            ..Settings::default()
        }
    } else {
        Settings::default()
    }
}

/// The STEP reader's mesh of loft_overhang lets the top cut all of face 7, so its plan has no left
/// setup; the CLI's coarse stored mesh adds one (CamCraftLabs#336, see
/// loft_overhang_six_sides_plans_differ_only_by_the_left_setup_of_face_7 in
/// crates/machinability-web/tests/parts.rs). Its findings and score are the same.
const PLAN_BY_MESH: &str = "loft_overhang";

/// What the plugin's reply and the CLI must agree on (for PLAN_BY_MESH, all but the setups).
fn key(
    name: &str,
    rules: &Value,
    setups: &Value,
    dirs: &Value,
    score: f64,
    verdict: &Value,
) -> String {
    if name == PLAN_BY_MESH {
        return format!("{rules} score {score:.6} {verdict}");
    }
    format!("{rules} setups {setups} {dirs} score {score:.6} {verdict}")
}

fn plugin_key(step: &str, name: &str) -> String {
    let r = match machinability_plugin::rate(step, &settings(name), &[name.into()], &[]) {
        Ok(r) => r,
        Err(e) => return format!("error: {e}"),
    };
    let v = &r.reply;
    key(
        name,
        &v["rules"],
        &v["setups"],
        &v["setup_directions"],
        v["score"].as_f64().expect("score"),
        &v["verdict"],
    )
}

fn cli_key(brep_json: &str, name: &str) -> String {
    let b = Brep::from_json(brep_json).expect("brep json");
    let a = analyze(name, &b, &settings(name)).expect("analysis");
    let mut rules: BTreeMap<String, u64> = BTreeMap::new();
    for f in &a.report.findings {
        *rules.entry(f.rule_id.clone()).or_default() += 1;
    }
    key(
        name,
        &serde_json::json!(rules),
        &serde_json::json!(a.setups),
        &serde_json::json!(a.setup_directions),
        a.score,
        &serde_json::json!(a.verdict),
    )
}

#[test]
fn every_part_gives_the_cli_findings() {
    let mut fails = Vec::new();
    let mut solidcraft = 0;
    for p in parts() {
        let (cli, plugin) = (
            cli_key(&read(&format!("parts/{p}.brep.json")), &p),
            plugin_key(&read(&format!("parts/{p}.step")), &p),
        );
        if cli != plugin {
            fails.push(format!("{p}:\n  cli    {cli}\n  plugin {plugin}"));
        }
        // The parts as SolidCraft exports them; the three of the web research pass have no
        // stored SolidCraft output (machinability's AWAITING_OUTPUT), and CI makes them.
        if std::path::Path::new(&data(&format!("solidcraft/{p}.step"))).is_file() {
            solidcraft += 1;
            let (cli, plugin) = (
                cli_key(&read(&format!("solidcraft/{p}.brep.json")), &p),
                plugin_key(&read(&format!("solidcraft/{p}.step")), &p),
            );
            if cli != plugin {
                fails.push(format!(
                    "{p} (SolidCraft):\n  cli    {cli}\n  plugin {plugin}"
                ));
            }
        }
    }
    assert!(solidcraft >= 10, "only {solidcraft} SolidCraft parts");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn the_reply_counts_match_expected_json() {
    let exp = expected();
    // expected.json is made with the six sides allowed (its note; the default is the top only,
    // CamCraftLabs#261).
    let six = Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    for p in parts() {
        let r = machinability_plugin::rate(
            &read(&format!("parts/{p}.step")),
            &six,
            std::slice::from_ref(&p),
            &[],
        )
        .expect("rate");
        let want = &exp["parts"][&p];
        assert_eq!(r.reply["rules"], want["rules"], "{p}");
        if p == PLAN_BY_MESH {
            // the STEP mesh: top, right, back, front (no left; see PLAN_BY_MESH)
            assert_eq!(r.reply["setups"], 4, "{p}");
        } else {
            assert_eq!(r.reply["setups"], want["setups"], "{p}");
        }
        let n: u64 = want["rules"]
            .as_object()
            .expect("rules")
            .values()
            .filter_map(Value::as_u64)
            .sum();
        assert_eq!(r.reply["finding_count"], n, "{p}");
        assert_eq!(
            r.reply["findings"].as_array().map(Vec::len),
            Some(n as usize),
            "{p}"
        );
    }
}

/// CamCraftLabs#314: the plugin rates the bent sheet bracket with the same new rules: a sheet
/// part, a closed fold and the waste, and a verdict that says it is better made another way.
#[test]
fn the_plugin_rates_the_sheet_bracket_as_a_sheet_part() {
    let r = machinability_plugin::rate(
        &read("parts/sheet_bracket.step"),
        &Settings::default(),
        &["sheet_bracket".into()],
        &[],
    )
    .expect("rate");
    let v = &r.reply;
    for rule in ["MACH-SHEET-PART", "MACH-CLOSED-FOLD", "MACH-WASTE"] {
        assert_eq!(v["rules"][rule], 1, "{rule}: {}", v["rules"]);
    }
    let verdict = v["verdict"].as_str().expect("verdict");
    assert!(
        verdict.ends_with("better made another way: cut and bent from sheet"),
        "{verdict}"
    );
    assert!(v["score"].as_f64().expect("score") <= 10.0);
}

#[test]
fn a_file_that_is_not_step_is_refused() {
    let e = machinability_plugin::rate("not a step file", &Settings::default(), &[], &[])
        .err()
        .expect("refused");
    assert!(e.contains("not a STEP file"), "{e}");
}
