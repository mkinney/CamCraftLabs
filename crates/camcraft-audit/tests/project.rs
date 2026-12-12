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
    let found = audit(&project(entities), "p.camproj", None).unwrap();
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
fn setup_names_a_missing_work_offset() {
    let mut entities = vec![
        op("A", "EM6", 2.0, 1200.0),
        tool("EM6", 1),
        json!({ "name": "Setup1", "kind": "setup", "setup": { "stock": "Stock", "wcs": "G55" } }),
        json!({ "name": "G54", "kind": "wcs", "translation": [0.0, 0.0, 0.0] }),
    ];
    // The rule fires only when the project carries work offsets at all.
    entities.retain(|e| e["kind"].as_str() != Some("wcs"));
    assert_eq!(rules_of(entities), Vec::<String>::new());
    let mut entities = vec![
        op("A", "EM6", 2.0, 1200.0),
        tool("EM6", 1),
        json!({ "name": "Setup1", "kind": "setup", "setup": { "stock": "Stock", "wcs": "G55" } }),
        json!({ "name": "G54", "kind": "wcs", "translation": [0.0, 0.0, 0.0] }),
    ];
    entities.push(json!({ "name": "Stock2", "kind": "stock", "translation": [50.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 4.0, "dy": 4.0, "dz": 4.0 } } }));
    let ids = rules_of(entities);
    assert_eq!(ids, ["PRJ-SET-04"]);
}

#[test]
fn reach_deeper_than_the_flutes() {
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["params"]["contour"]["top_z"] = json!({ "reference": "fixed", "offset": 20.0 });
    e["operation"]["params"]["contour"]["bottom_z"] =
        json!({ "reference": "fixed", "offset": 0.0 });
    assert_eq!(rules_of(vec![e, tool("EM6", 1)]), ["PRJ-TOOL-05"]);
    // A depth within the flute length is clean, and so is a 3D kind.
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["params"]["contour"]["top_z"] = json!({ "reference": "fixed", "offset": 12.0 });
    e["operation"]["params"]["contour"]["bottom_z"] =
        json!({ "reference": "fixed", "offset": 0.0 });
    assert!(rules_of(vec![e, tool("EM6", 1)]).is_empty());
    // The 3D kind at a depth past the flutes: its Z range follows a surface,
    // so the flute length is not its reach and the rule stays silent.
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["params"] = json!({ "pocket3d": {
        "stepdown": 2.0, "feed": 1200.0,
        "top_z": { "reference": "fixed", "offset": 20.0 },
        "bottom_z": { "reference": "fixed", "offset": 0.0 } } });
    assert!(rules_of(vec![e, tool("EM6", 1)]).is_empty());
}

#[test]
fn an_operation_that_never_reaches_the_stock_cuts_air() {
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["cache"] = json!({ "moves": [
        { "kind": "rapid", "from": [0.0, 0.0, 20.0], "to": [0.0, 0.0, 20.0] },
        { "kind": "feed", "from": [0.0, 0.0, 20.0], "to": [5.0, 0.0, 15.0], "feed": 1200.0 }
    ] });
    assert_eq!(rules_of(vec![e, tool("EM6", 1)]), ["PRJ-OPS-04"]);
    // A move at or below the stock top (z 10) cuts.
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["cache"] = json!({ "moves": [
        { "kind": "plunge", "from": [0.0, 0.0, 12.0], "to": [0.0, 0.0, 8.0] }
    ] });
    assert!(rules_of(vec![e, tool("EM6", 1)]).is_empty());
}

#[test]
fn a_clearance_below_the_stock_top_is_reported() {
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["params"]["contour"]["clearance_z"] =
        json!({ "reference": "fixed", "offset": 5.0 });
    assert_eq!(rules_of(vec![e, tool("EM6", 1)]), ["PRJ-OPS-05"]);
    // At or above the stock top (z 10) is clean.
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["operation"]["params"]["contour"]["clearance_z"] =
        json!({ "reference": "top_of_stock", "offset": 2.0 });
    assert!(rules_of(vec![e, tool("EM6", 1)]).is_empty());
}

#[test]
fn operation_names_are_unique_and_present() {
    assert_eq!(
        rules_of(vec![
            op("A", "EM6", 2.0, 1200.0),
            op("A", "EM6", 2.0, 1200.0),
            tool("EM6", 1)
        ]),
        ["PRJ-DOC-01"]
    );
    let mut e = op("A", "EM6", 2.0, 1200.0);
    e["name"] = json!("");
    assert_eq!(rules_of(vec![e, tool("EM6", 1)]), ["PRJ-DOC-01"]);
}

#[test]
fn measured_and_limit_are_shown() {
    let found = audit(
        &project(vec![op("A", "EM6", 20.0, 1200.0), tool("EM6", 1)]),
        "p.camproj",
        None,
    )
    .unwrap();
    assert_eq!(found[0].why.measured.as_deref(), Some("stepdown 20"));
    assert_eq!(found[0].why.limit.as_deref(), Some("flute length 15"));
}

#[test]
fn not_a_project_is_an_error_with_the_file_name() {
    let e = audit("[1,2]", "x.camproj", None).unwrap_err();
    assert!(e.contains("x.camproj"), "{e}");
    assert!(audit("nope", "x.camproj", None).is_err());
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
    let (mut seen, mut sheets, mut bad) = (0, 0, Vec::new());
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "camproj") {
                // A project whose post was refused (CamCraft wrote refusal.txt)
                // has no posted program to check.
                if p.parent().is_some_and(|d| d.join("refusal.txt").exists()) {
                    continue;
                }
                seen += 1;
                let text = std::fs::read_to_string(&p).unwrap();
                let nc_path = p.with_extension("nc");
                let nc = std::fs::read_to_string(&nc_path).ok();
                let nc_label = nc_path.display().to_string();
                let posted = nc.as_ref().map(|t| (t.as_str(), nc_label.as_str()));
                // The setup sheet CamCraft exported from the project, when the
                // directory has one (`<name>.sheet.txt`).
                let sheet_path = p.with_extension("sheet.txt");
                let sheet = std::fs::read_to_string(&sheet_path).ok();
                sheets += usize::from(sheet.is_some());
                let sheet_label = sheet_path.display().to_string();
                let sheet = sheet.as_ref().map(|t| (t.as_str(), sheet_label.as_str()));
                for f in
                    camcraft_audit::sheet::audit(&text, &p.display().to_string(), posted, sheet)
                        .unwrap()
                {
                    bad.push(format!("{}: {} {}", p.display(), f.rule_id, f.what));
                }
            }
        }
    }
    assert!(seen > 0, "no .camproj under the catalog directory");
    eprintln!("{seen} projects, {sheets} with a setup sheet");
    assert!(
        bad.is_empty(),
        "{} projects, findings:\n{}",
        seen,
        bad.join("\n")
    );
}
