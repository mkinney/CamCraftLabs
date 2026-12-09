//! The owner's done-means for the full project review (CamCraftLabs#19):
//! every seeded fault is reported with all the fields of the shared finding
//! form (CamCraftLabs#34), one fault in each area of the review. One seeded
//! project per `audit_project` rule, through the public `audit` call, from
//! one clean project; the seeded set must equal the rule table of
//! `docs/camcraft-audit.md`, so a rule without a seeded fault (or a seeded
//! rule the guide does not list) fails here. Our own tests; no outside source.

use std::collections::BTreeSet;

use camcraft_audit::audit_project::audit;
use serde_json::{Value, json};

const GUIDE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/camcraft-audit.md"
));

/// The program the clean project posts: one section with its comment, in
/// millimeters, cutting below the stock top (Z 10) and retracting to the
/// operation's clearance height (Z 25).
const NC: &str = "(OPERATION: P - POCKET - G54)\nG21\nG00 X0. Y0. Z11.\nG01 Z5. F600.\nG01 X4.\nG01 Y4.\nG01 X-4.\nG00 Z25.\n";

fn tool(name: &str, number: i64) -> Value {
    json!({ "name": name, "kind": "tool", "tool": {
        "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0, "rpm": 9500.0,
        "flutes": 4, "number": number } })
}

fn op(name: &str, tool: &str) -> Value {
    json!({ "name": name, "kind": "operation", "operation": { "order": 0, "tool": tool,
        "params": { "pocket": { "stepdown": 2.0, "stepover": 2.0, "feed": 1200.0,
            "plunge_feed": 300.0, "clearance_z": { "reference": "fixed", "offset": 25.0 } } } } })
}

fn stock() -> Value {
    json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } })
}

fn part(half: f64) -> Value {
    json!({ "name": "part", "translation": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0],
        "facets": [[[-half, -4.0, 0.0], [half, -4.0, 0.0], [half, 4.0, 8.0]]] })
}

/// The clean project: one tool, one pocket operation, one stock.
fn clean() -> Value {
    json!({ "version": 88, "entities": [op("P", "T"), tool("T", 1), stock()] })
}

/// The clean project with a machine that states every limit the machine
/// rules read.
fn with_machine() -> Value {
    let mut d = clean();
    d["machine"] = json!({ "path": "built-in: test", "machine": {
        "model": "Test", "spindle_min": 100.0, "spindle_max": 12000.0, "max_tool_number": 12,
        "axes": [{ "name": "X", "feed": 4000.0 }, { "name": "Y", "feed": 4000.0 },
                 { "name": "Z", "feed": 4000.0 }] } });
    d
}

fn ents(d: &mut Value) -> &mut Vec<Value> {
    d["entities"].as_array_mut().unwrap()
}

fn params(d: &mut Value) -> &mut Value {
    &mut d["entities"][0]["operation"]["params"]["pocket"]
}

fn setup(name: &str, x: f64) -> Value {
    json!({ "name": name, "kind": "setup", "translation": [x, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0],
        "setup": { "stock": "Stock", "wcs": "G54", "work_offset": "G54" } })
}

/// One seeded faulty project per rule: `(area of the owner's table, rule,
/// project, posted program)`.
fn seeded() -> Vec<(&'static str, &'static str, Value, Option<String>)> {
    let mut s = Vec::new();
    let mut add =
        |area, rule, d: Value, nc: Option<&str>| s.push((area, rule, d, nc.map(String::from)));

    // Tools.
    let mut d = clean();
    ents(&mut d)[0]["operation"]["tool"] = json!("GONE");
    ents(&mut d).remove(1);
    add("tools", "PRJ-TOOL-01", d, None);
    let mut d = clean();
    ents(&mut d).extend([op("Q", "U"), tool("U", 1)]);
    add("tools", "PRJ-TOOL-02", d, None);
    let mut d = clean();
    ents(&mut d).push(tool("U", 2));
    add("tools", "PRJ-TOOL-03", d, None);
    let mut d = clean();
    ents(&mut d)[1]["tool"]["flute_len"] = json!(0.0);
    add("tools", "PRJ-TOOL-04", d, None);
    let mut d = clean();
    params(&mut d)["top_z"] = json!({ "reference": "fixed", "offset": 20.0 });
    params(&mut d)["bottom_z"] = json!({ "reference": "fixed", "offset": 0.0 });
    add("tools", "PRJ-TOOL-05", d, None);
    let mut d = with_machine();
    ents(&mut d)[1]["tool"]["number"] = json!(20);
    add("tools", "PRJ-TOOL-06", d, None);

    // Operations.
    let mut d = clean();
    params(&mut d)["stepdown"] = json!(20.0);
    add("operations", "PRJ-OPS-01", d, None);
    let mut d = clean();
    let order = |name: &str, kind: &str, n: i64| {
        json!({ "name": name, "kind": "operation", "operation": { "order": n, "tool": "T",
            "src": { "entity": { "name": "part" } }, "params": { kind: { "stepdown": 1.0 } } } })
    };
    ents(&mut d).remove(0);
    ents(&mut d).extend([
        part(4.0),
        order("F", "finish3d", 0),
        order("R", "pocket3d", 1),
    ]);
    add("operations", "PRJ-OPS-02", d, None);
    let mut d = clean();
    params(&mut d)["stepover"] = json!(7.0);
    add("operations", "PRJ-OPS-03", d, None);
    let mut d = clean();
    ents(&mut d)[0]["operation"]["cache"] = json!({ "moves": [
        { "kind": "rapid", "from": [0.0, 0.0, 20.0], "to": [0.0, 0.0, 20.0] },
        { "kind": "feed", "from": [0.0, 0.0, 20.0], "to": [4.0, 0.0, 15.0], "feed": 1200.0 }] });
    add("operations", "PRJ-OPS-04", d, None);
    let mut d = clean();
    params(&mut d)["clearance_z"] = json!({ "reference": "fixed", "offset": 5.0 });
    add("operations", "PRJ-OPS-05", d, None);

    // Setup.
    let mut d = clean();
    ents(&mut d).remove(2);
    add("setup", "PRJ-SET-01", d, None);
    let mut d = clean();
    ents(&mut d)[0]["operation"]["src"] = json!({ "entity": { "name": "part" } });
    ents(&mut d).push(part(10.0));
    add("setup", "PRJ-SET-02", d, None);
    let mut d = clean();
    ents(&mut d).push(json!({ "name": "S", "kind": "setup", "setup": { "stock": "Blank" } }));
    add("setup", "PRJ-SET-03", d, None);
    let mut d = clean();
    ents(&mut d).extend([
        json!({ "name": "S", "kind": "setup", "setup": { "stock": "Stock", "wcs": "G55" } }),
        json!({ "name": "G54", "kind": "wcs", "translation": [0.0, 0.0, 0.0] }),
    ]);
    add("setup", "PRJ-SET-04", d, None);
    let mut d = clean();
    ents(&mut d).extend([setup("S1", 0.0), setup("S2", 10.0)]);
    d["post_options"] = json!({ "between_setups": "continue" });
    add("setup", "PRJ-SET-05", d, None);

    // Settings: the project's unit against the posted program's.
    let mut d = clean();
    d["units"] = json!("in");
    add("settings", "PRJ-SET-06", d, Some(NC));

    // Feeds and speeds.
    let mut d = clean();
    ents(&mut d)[1]["tool"]["rpm"] = json!(0.0);
    add("feeds and speeds", "PRJ-FS-01", d, None);
    let mut d = clean();
    ents(&mut d)[1]["tool"]["flutes"] = json!(0);
    add("feeds and speeds", "PRJ-FS-02", d, None);
    let mut d = clean();
    params(&mut d)["feed"] = json!(0.0);
    add("feeds and speeds", "PRJ-FS-03", d, None);
    let mut d = with_machine();
    ents(&mut d)[1]["tool"]["rpm"] = json!(20000.0);
    add("feeds and speeds", "PRJ-FS-04", d, None);
    let mut d = with_machine();
    params(&mut d)["feed"] = json!(8000.0);
    add("feeds and speeds", "PRJ-FS-05", d, None);

    // Documentation.
    let mut d = clean();
    ents(&mut d).push(op("P", "T"));
    add("documentation", "PRJ-DOC-01", d, None);
    let mut d = clean();
    d["program"] = json!({ "number": 7 });
    let o1 = format!("O0001\n{NC}");
    add("documentation", "PRJ-DOC-02", d, Some(&o1));
    let bare = NC.replace("(OPERATION: P - POCKET - G54)", "(OPERATION: P)");
    add("documentation", "PRJ-DOC-03", clean(), Some(&bare));

    // The posted program against the project.
    let other = NC.replace("OPERATION: P ", "OPERATION: Q ");
    add("posted output", "PRJ-NC-01", clean(), Some(&other));
    let air = format!("{NC}G00 X5000. Y5000. Z25.\n");
    add("posted output", "PRJ-NC-02", clean(), Some(&air));
    let hop = NC.replace(
        "G00 Z25.\n",
        "G00 Z12.\nG00 X-4. Y-4. Z12.\nG01 Z5.\nG00 Z25.\n",
    );
    add("posted output", "PRJ-NC-03", clean(), Some(&hop));
    s
}

fn audit_doc(d: &Value, nc: Option<&str>) -> Vec<findings::Finding> {
    audit(&d.to_string(), "p.camproj", nc.map(|t| (t, "p.nc"))).unwrap()
}

#[test]
fn the_clean_project_has_no_finding_with_and_without_its_program() {
    assert!(audit_doc(&clean(), None).is_empty());
    assert!(audit_doc(&clean(), Some(NC)).is_empty());
    assert!(audit_doc(&with_machine(), Some(NC)).is_empty());
}

#[test]
fn every_seeded_fault_is_reported_alone_with_every_field_of_the_form() {
    for (area, rule, d, nc) in seeded() {
        let found = audit_doc(&d, nc.as_deref());
        let ids: Vec<&str> = found.iter().map(|f| f.rule_id.as_str()).collect();
        assert_eq!(ids, [rule], "{area}: the seeded fault of {rule}");
        for f in &found {
            f.validate().unwrap_or_else(|e| panic!("{area}: form: {e}"));
            // Where: the file and the operation, tool or setup by name.
            assert!(f.location.file.is_some(), "{rule}: no file");
            assert!(f.location.detail.is_some(), "{rule}: no detail");
            // Why, with its source: the project's own data, the program it
            // posted, or a cited formula record of the repository.
            let src = f.why.source.show();
            assert!(
                ["p.camproj", "p.nc", "data/formulas/"]
                    .iter()
                    .any(|s| src.contains(s)),
                "{rule}: {src}"
            );
            assert!(!f.suggestions.is_empty(), "{rule}: no suggestion");
        }
    }
}

#[test]
fn the_seeded_rules_are_the_guides_rules_and_cover_every_area() {
    let documented: BTreeSet<&str> = GUIDE
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .filter(|id| id.starts_with("PRJ-"))
        .collect();
    let cases = seeded();
    let seeded: BTreeSet<&str> = cases.iter().map(|c| c.1).collect();
    assert_eq!(seeded.len(), cases.len(), "a rule is seeded twice");
    assert_eq!(seeded, documented, "seeded rules against the guide's table");
    let areas: BTreeSet<&str> = cases.iter().map(|c| c.0).collect();
    // The six areas of the owner's table, plus the issue's posted-output checks.
    for area in [
        "settings",
        "setup",
        "tools",
        "operations",
        "feeds and speeds",
        "documentation",
        "posted output",
    ] {
        assert!(areas.contains(area), "no seeded fault in {area}");
    }
}
