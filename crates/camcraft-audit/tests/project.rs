//! `audit_project` on projects written here, in the shape of CamCraft's
//! catalog projects: one clean, and one seeded fault for each rule.

use camcraft_audit::audit_project::audit;
use serde_json::{Value, json};

fn tool(name: &str, number: i64) -> Value {
    json!({ "name": name, "kind": "tool", "tool": {
        "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0, "rpm": 9500.0, "flutes": 4,
        "number": number } })
}

fn op(name: &str, tool: &str, stepdown: f64, feed: f64) -> Value {
    json!({ "name": name, "kind": "operation", "operation": {
        "order": 0, "tool": tool, "params": { "contour": { "stepdown": stepdown, "feed": feed } } } })
}

fn project(entities: Vec<Value>) -> String {
    json!({ "version": 85, "entities": entities }).to_string()
}

fn rules_of(mut entities: Vec<Value>) -> Vec<String> {
    entities.push(json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } }));
    let found = audit(&project(entities), "p.camproj").unwrap();
    for f in &found {
        f.validate().unwrap_or_else(|e| panic!("form: {e}"));
    }
    found.into_iter().map(|f| f.rule_id).collect()
}

#[test]
fn clean_project_has_no_findings() {
    assert!(rules_of(vec![op("Contour", "EM6", 2.0, 1200.0), tool("EM6", 1)]).is_empty());
}

#[test]
fn undefined_tool() {
    assert_eq!(
        rules_of(vec![op("Contour", "GONE", 2.0, 1200.0)]),
        ["PRJ-TOOL-01"]
    );
}

#[test]
fn shared_tool_number() {
    let ids = rules_of(vec![
        op("A", "EM6", 2.0, 1200.0),
        op("B", "EM8", 2.0, 1200.0),
        tool("EM6", 1),
        tool("EM8", 1),
    ]);
    assert_eq!(ids, ["PRJ-TOOL-02"]);
}

#[test]
fn unused_tool() {
    assert_eq!(
        rules_of(vec![
            op("A", "EM6", 2.0, 1200.0),
            tool("EM6", 1),
            tool("EM8", 2)
        ]),
        ["PRJ-TOOL-03"]
    );
}

#[test]
fn tool_without_flute_length() {
    let mut t = tool("EM6", 1);
    t["tool"]["flute_len"] = json!(0.0);
    assert_eq!(
        rules_of(vec![op("A", "EM6", 2.0, 1200.0), t]),
        ["PRJ-TOOL-04"]
    );
}

#[test]
fn other_milling_kinds_need_a_flute_length_too() {
    for kind in [
        "ball_nose",
        "bull_nose",
        "reamer",
        "counterbore",
        "t_slot",
        "dovetail",
        "thread_mill",
        "thread_mill_single",
        "form_mill",
        "taper",
    ] {
        let mut t = tool("T", 1);
        t["tool"]["kind"] = json!(kind);
        t["tool"]["flute_len"] = json!(0.0);
        assert_eq!(
            rules_of(vec![op("A", "T", 2.0, 1200.0), t]),
            ["PRJ-TOOL-04"],
            "{kind}"
        );
    }
}

#[test]
fn lathe_tools_have_no_flute_length_rule() {
    let mut t = tool("T", 1);
    t["tool"]["kind"] = json!("turning");
    t["tool"]["flute_len"] = json!(0.0);
    assert!(rules_of(vec![op("A", "T", 2.0, 1200.0), t]).is_empty());
}

#[test]
fn stepdown_deeper_than_flutes() {
    assert_eq!(
        rules_of(vec![op("A", "EM6", 20.0, 1200.0), tool("EM6", 1)]),
        ["PRJ-OPS-01"]
    );
}

#[test]
fn measured_and_limit_are_shown() {
    let found = audit(
        &project(vec![op("A", "EM6", 20.0, 1200.0), tool("EM6", 1)]),
        "p.camproj",
    )
    .unwrap();
    assert_eq!(found[0].why.measured.as_deref(), Some("stepdown 20"));
    assert_eq!(found[0].why.limit.as_deref(), Some("flute length 15"));
}

#[test]
fn not_a_project_is_an_error_with_the_file_name() {
    let e = audit("[1,2]", "x.camproj").unwrap_err();
    assert!(e.contains("x.camproj"), "{e}");
    assert!(audit("nope", "x.camproj").is_err());
}

/// The catalog of a CamCraft checkout, when `CAMCRAFT_CATALOG` names its
/// `examples/catalog` directory: no catalog project may have a finding that
/// a review would not confirm. Skipped (and said so) when it is not set.
#[test]
fn catalog_projects_are_clean_when_a_checkout_is_given() {
    let Some(dir) = std::env::var_os("CAMCRAFT_CATALOG") else {
        eprintln!("CAMCRAFT_CATALOG not set: catalog run skipped");
        return;
    };
    let mut stack = vec![std::path::PathBuf::from(dir)];
    let (mut seen, mut bad) = (0, Vec::new());
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "camproj") {
                seen += 1;
                let text = std::fs::read_to_string(&p).unwrap();
                for f in audit(&text, &p.display().to_string()).unwrap() {
                    bad.push(format!("{}: {} {}", p.display(), f.rule_id, f.what));
                }
            }
        }
    }
    assert!(seen > 0, "no .camproj under the catalog directory");
    assert!(
        bad.is_empty(),
        "{} projects, findings:\n{}",
        seen,
        bad.join("\n")
    );
}
