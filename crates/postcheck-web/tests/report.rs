//! The JSON that the page reads: the controls, the seeded example, limits, the cut of a long list,
//! and that what was not checked is always in the answer (CamCraftLabs#663).

use camcraft_postcheck::binding::BUILTIN;
use postcheck_web::report::{MAX_FINDINGS, check_json, controls_json, title};
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("../web/example.nc");
const CONTROL: &str = "tormach-pathpilot";
/// A start with every state set, so that the lines after it are judged alone.
const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z1\n";

fn run(control: &str, limits: &str, program: &str) -> Value {
    serde_json::from_str(&check_json(control, limits, program)).expect("JSON")
}

fn findings(r: &Value) -> Vec<(u64, String, String)> {
    let text = |v: &Value| v.as_str().expect("text").to_string();
    r["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|f| {
            (
                f["line"].as_u64().expect("line"),
                text(&f["check"]),
                text(&f["severity"]),
            )
        })
        .collect()
}

#[test]
fn every_built_in_control_is_listed_with_a_name() {
    let list: Vec<Value> = serde_json::from_str(&controls_json()).expect("JSON");
    let ids: Vec<&str> = list.iter().filter_map(|c| c["id"].as_str()).collect();
    assert_eq!(ids, BUILTIN);
    for id in BUILTIN {
        assert_ne!(title(id), id, "{id} has no name for the page");
    }
}

#[test]
fn the_example_shows_its_four_seeded_faults_with_their_citations() {
    let r = run(CONTROL, "", EXAMPLE);
    let want = [
        (10, "arc-radius", "warning"),
        (12, "cycle-words", "error"),
        (17, "length-after-change", "warning"),
        (20, "machine-move-mode", "error"),
    ];
    assert_eq!(
        findings(&r),
        want.map(|(l, c, s)| (l, c.to_string(), s.to_string()))
    );
    assert_eq!(
        (&r["errors"], &r["warnings"], &r["skipped_total"]),
        (&json!(2), &json!(2), &json!(0))
    );
    for f in r["findings"].as_array().expect("findings") {
        assert_eq!(f["cite"]["basis"], "fact");
        assert!(f["cite"]["page"].as_u64().is_some_and(|p| p > 0), "{f}");
        assert!(
            f["cite"]["source"].as_str().is_some_and(|s| !s.is_empty()),
            "{f}"
        );
        // The line of the program is the line that the finding names.
        let n = f["line"].as_u64().expect("line") as usize;
        assert_eq!(f["block"].as_str(), EXAMPLE.lines().nth(n - 1), "{f}");
    }
    // The arc tolerance is from the router's manual: the claim says so.
    assert_eq!(
        r["findings"][0]["cite"]["claim"],
        "G02 (24R router-center) alarm if: start/end radii differ >0.0002 in. or >0.002 mm, or G10/G28/G30/G92"
    );
}

#[test]
fn machine_limits_are_checked_and_cite_what_the_user_typed() {
    let limits = r#"{"units":"in","source":"my manual, p. 3","x":[-1,1],"spindle_max":900}"#;
    let r = run(CONTROL, limits, &format!("{HEAD}G1 X2 F10\n"));
    let hits: Vec<&Value> = r["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|f| f["category"] == "soft limits")
        .collect();
    assert_eq!(hits.len(), 2, "{r}");
    for f in hits {
        assert_eq!(
            f["cite"],
            json!({ "basis": "limits", "source": "my manual, p. 3" })
        );
    }
    let bad = run(CONTROL, r#"{"units":"ft","source":"x"}"#, "G0 X1\n");
    assert_eq!(bad["ok"], false);
    assert!(
        bad["error"]
            .as_str()
            .is_some_and(|e| e.contains("machine limits"))
    );
}

#[test]
fn a_category_without_a_fact_and_a_line_not_checked_are_in_the_answer() {
    let r = run(
        "fanuc-0if-mc",
        "",
        &format!("{HEAD}#1=5\nG1 X#1 F10\nM30\n"),
    );
    let no_fact: Vec<&str> = r["no_fact"]
        .as_array()
        .expect("no_fact")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(no_fact.contains(&"modal groups"), "{no_fact:?}");
    // Soft limits are not a missing fact: the page names the limits that were not typed.
    assert!(!no_fact.contains(&"soft limits"), "{no_fact:?}");
    let total = r["skipped_total"].as_u64().expect("total");
    let listed = r["skipped"].as_array().expect("skipped");
    assert!(total > 0 && listed.len() as u64 == total, "{r}");
    assert!(
        listed
            .iter()
            .all(|s| s["line"].is_u64() && s["reason"].is_string())
    );
}

#[test]
fn a_long_list_is_cut_with_the_errors_kept() {
    // Each tool change with no G43 gives a warning; the one error stands on the last line.
    let change = "T2 M6\nS1000 M3\nG1 X1 F10\n";
    let n = MAX_FINDINGS + 50;
    let r = run(
        CONTROL,
        "",
        &format!("{HEAD}{}G90 G91 X1\n", change.repeat(n)),
    );
    let total = r["errors"].as_u64().expect("errors") + r["warnings"].as_u64().expect("warnings");
    assert!(total > MAX_FINDINGS as u64, "{total}");
    let shown = findings(&r);
    assert_eq!(shown.len(), MAX_FINDINGS);
    assert!(
        shown.is_sorted_by_key(|f| f.0),
        "the shown ones are in line order"
    );
    let errors = shown.iter().filter(|f| f.2 == "error").count() as u64;
    assert!(errors > 0 && errors == r["errors"].as_u64().expect("errors"));
}

#[test]
fn an_unknown_control_is_an_error_and_an_empty_program_has_no_blocks() {
    assert_eq!(run("nope", "", EXAMPLE)["ok"], false);
    let r = run(CONTROL, "", "");
    assert_eq!((&r["ok"], &r["blocks"]), (&json!(true), &json!(0)));
}
