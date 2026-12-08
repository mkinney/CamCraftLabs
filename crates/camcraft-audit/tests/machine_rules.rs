//! Seeded faults for the rules that read the project's machine, its setups
//! and its posted program against the project: PRJ-TOOL-06 (tool number in
//! the machine's range), PRJ-FS-04 (rpm in the spindle range), PRJ-FS-05
//! (feeds against the axis limits), PRJ-TOOL-07 (a smaller unused tool for
//! a tool used once), PRJ-SET-05 (two setups at one work offset), the
//! setup-aware PRJ-OPS-02, and the posted-program comparisons PRJ-SET-06,
//! PRJ-DOC-02 and PRJ-DOC-03.

use camcraft_audit::audit_project::audit;
use serde_json::{Value, json};

fn tool(name: &str, number: i64) -> Value {
    json!({ "name": name, "kind": "tool", "tool": {
        "kind": "end_mill", "diameter": 6.0, "flute_len": 15.0, "feed": 1800.0, "rpm": 9500.0, "flutes": 4,
        "number": number } })
}

fn op(name: &str, tool: &str, feed: f64) -> Value {
    json!({ "name": name, "kind": "operation", "operation": {
        "order": 0, "tool": tool, "params": { "contour": { "stepdown": 2.0, "feed": feed } } } })
}

fn stock() -> Value {
    json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } })
}

/// A project with a machine that states every limit the tests seed against.
fn with_machine(entities: Vec<Value>) -> Value {
    let mut entities = entities;
    entities.push(stock());
    json!({ "version": 88,
        "machine": { "path": "built-in: test", "machine": {
            "model": "Test", "spindle_min": 100.0, "spindle_max": 12000.0, "tool_count": 12,
            "axes": [
                { "name": "X", "feed": 4000.0 },
                { "name": "Y", "feed": 4000.0 },
                { "name": "Z", "feed": 4000.0 }
            ] } },
        "entities": entities })
}

fn rules_of(doc: Value, nc: Option<(&str, &str)>) -> Vec<String> {
    let found = audit(&doc.to_string(), "p.camproj", nc).unwrap();
    for f in &found {
        f.validate().unwrap_or_else(|e| panic!("form: {e}"));
    }
    found.into_iter().map(|f| f.rule_id).collect()
}

#[test]
fn a_tool_number_outside_the_machine_range_is_reported() {
    let ids = rules_of(
        with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 20)]),
        None,
    );
    assert_eq!(ids, ["PRJ-TOOL-06"]);
    // A number the machine has is clean, and so is a project with no machine.
    assert!(
        rules_of(
            with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 12)]),
            None
        )
        .is_empty()
    );
    let mut doc = with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 20)]);
    doc.as_object_mut().unwrap().remove("machine");
    assert!(rules_of(doc, None).is_empty());
}

#[test]
fn a_spindle_speed_outside_the_machine_range_is_reported() {
    let mut t = tool("EM6", 1);
    t["tool"]["rpm"] = json!(20000.0);
    assert_eq!(
        rules_of(with_machine(vec![op("A", "EM6", 1200.0), t]), None),
        ["PRJ-FS-04"]
    );
    // Inside the stated range is clean.
    let mut t = tool("EM6", 1);
    t["tool"]["rpm"] = json!(12000.0);
    assert!(rules_of(with_machine(vec![op("A", "EM6", 1200.0), t]), None).is_empty());
}

#[test]
fn a_feed_above_the_machine_limit_is_reported() {
    assert_eq!(
        rules_of(
            with_machine(vec![op("A", "EM6", 8000.0), tool("EM6", 1)]),
            None
        ),
        ["PRJ-FS-05"]
    );
    // The plunge feed is compared against the Z axis' feed.
    let mut e = op("A", "EM6", 1200.0);
    e["operation"]["params"]["contour"]["plunge_feed"] = json!(500.0);
    let mut doc = with_machine(vec![e, tool("EM6", 1)]);
    doc["machine"]["machine"]["axes"][2]["feed"] = json!(300.0);
    assert_eq!(rules_of(doc, None), ["PRJ-FS-05"]);
    // At the limit is clean.
    assert!(
        rules_of(
            with_machine(vec![op("A", "EM6", 4000.0), tool("EM6", 1)]),
            None
        )
        .is_empty()
    );
}

#[test]
fn a_smaller_unused_tool_is_a_note_on_the_tool_used_once() {
    let mut small = tool("EM3", 2);
    small["tool"]["diameter"] = json!(3.0);
    let ids = rules_of(
        json!({ "version": 88, "entities": [op("A", "EM6", 1200.0), tool("EM6", 1), small, stock()] }),
        None,
    );
    assert_eq!(ids, ["PRJ-TOOL-03", "PRJ-TOOL-07"]);
    // A tool used twice draws no note, and a larger unused tool neither.
    let ids = rules_of(
        json!({ "version": 88, "entities": [
            op("A", "EM6", 1200.0), op("B", "EM6", 1200.0), tool("EM6", 1), small, stock()] }),
        None,
    );
    assert_eq!(ids, ["PRJ-TOOL-03"]);
    let mut big = tool("EM8", 2);
    big["tool"]["diameter"] = json!(8.0);
    assert_eq!(
        rules_of(
            json!({ "version": 88, "entities": [op("A", "EM6", 1200.0), tool("EM6", 1), big, stock()] }),
            None,
        ),
        ["PRJ-TOOL-03"]
    );
}

fn setup(name: &str, translation: [f64; 3], word: &str) -> Value {
    json!({ "name": name, "kind": "setup", "translation": translation,
        "rotation": [0.0, 0.0, 0.0, 1.0],
        "setup": { "stock": "Stock", "wcs": "G54", "work_offset": word } })
}

#[test]
fn two_setups_at_one_work_offset_with_different_placements() {
    let base = vec![op("A", "EM6", 1200.0), tool("EM6", 1), stock()];
    // Different placements (their own translations) at the same word.
    let mut entities = base.clone();
    entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
    entities.push(setup("S2", [10.0, 0.0, 0.0], "G54"));
    assert_eq!(
        rules_of(json!({ "version": 88, "entities": entities }), None),
        ["PRJ-SET-05"]
    );
    // The same placement at the same word is clean.
    let mut entities = base.clone();
    entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
    entities.push(setup("S2", [0.0, 0.0, 0.0], "G54"));
    assert!(rules_of(json!({ "version": 88, "entities": entities }), None).is_empty());
    // Different words are clean, whatever the placements.
    let mut entities = base.clone();
    entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
    entities.push(setup("S2", [10.0, 0.0, 0.0], "G55"));
    assert!(rules_of(json!({ "version": 88, "entities": entities }), None).is_empty());
    // Setups posted as their own files never share a program.
    let mut entities = base.clone();
    entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
    entities.push(setup("S2", [10.0, 0.0, 0.0], "G54"));
    let doc = json!({ "version": 88, "per_op_files": true, "entities": entities });
    assert!(rules_of(doc, None).is_empty());
    let mut entities = base.clone();
    entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
    entities.push(setup("S2", [10.0, 0.0, 0.0], "G54"));
    let doc = json!({ "version": 88,
        "post_options": { "between_setups": "file-per-setup" }, "entities": entities });
    assert!(rules_of(doc, None).is_empty());
    // A part_alignment one setup states and the other does not is a
    // different placement even at the same translation.
    let mut entities = base.clone();
    let mut s1 = setup("S1", [0.0, 0.0, 0.0], "G54");
    s1["setup"]["part_alignment"] = json!({ "rotation": [0.0, 0.0, 0.0, 1.0] });
    entities.push(s1);
    entities.push(setup("S2", [0.0, 0.0, 0.0], "G54"));
    assert_eq!(
        rules_of(json!({ "version": 88, "entities": entities }), None),
        ["PRJ-SET-05"]
    );
}

#[test]
fn order_is_compared_only_within_one_setup() {
    fn op3d(name: &str, kind: &str, order: i64, setup_name: Option<&str>) -> Value {
        let mut o = json!({ "name": name, "kind": "operation", "operation": {
            "order": order, "tool": "EM6", "src": "Model",
            "params": { kind: { "stepdown": 2.0, "feed": 1200.0 } } } });
        if let Some(s) = setup_name {
            o["operation"]["setup"] = json!(s);
        }
        o
    }
    let setups = vec![
        json!({ "name": "S1", "kind": "setup", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0], "setup": { "stock": "Stock" } }),
        json!({ "name": "S2", "kind": "setup", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0], "setup": { "stock": "Stock" } }),
    ];
    let base = vec![tool("EM6", 1), stock()];
    // Finish before rough inside one setup: the rule fires.
    let mut entities = base.clone();
    entities.extend(setups.clone());
    entities.push(op3d("Finish", "finish3d", 1, Some("S1")));
    entities.push(op3d("Rough", "pocket3d", 2, Some("S1")));
    assert_eq!(
        rules_of(json!({ "version": 88, "entities": entities }), None),
        ["PRJ-OPS-02"]
    );
    // Rough and finish in different setups: nothing to compare.
    let mut entities = base.clone();
    entities.extend(setups.clone());
    entities.push(op3d("Finish", "finish3d", 1, Some("S1")));
    entities.push(op3d("Rough", "pocket3d", 2, Some("S2")));
    assert!(rules_of(json!({ "version": 88, "entities": entities }), None).is_empty());
    // An operation with no setup of its own is left out, never guessed.
    let mut entities = base.clone();
    entities.extend(setups.clone());
    entities.push(op3d("Finish", "finish3d", 1, None));
    entities.push(op3d("Rough", "pocket3d", 2, None));
    assert!(rules_of(json!({ "version": 88, "entities": entities }), None).is_empty());
    // One setup: every operation runs in it, as before.
    let mut entities = base.clone();
    entities.extend(setups.into_iter().take(1));
    entities.push(op3d("Finish", "finish3d", 1, None));
    entities.push(op3d("Rough", "pocket3d", 2, None));
    assert_eq!(
        rules_of(json!({ "version": 88, "entities": entities }), None),
        ["PRJ-OPS-02"]
    );
}

const PROGRAM: &str =
    "(OPERATION: Pocket1 - POCKET - G54)\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";

fn doc_with(extra: Value) -> Value {
    let entities = vec![op("Pocket1", "EM6", 600.0), tool("EM6", 1), stock()];
    let mut doc = json!({ "version": 88, "entities": entities });
    for (k, v) in extra.as_object().unwrap() {
        doc[k] = v.clone();
    }
    doc
}

#[test]
fn the_posted_unit_must_match_the_projects() {
    let mm = "(OPERATION: Pocket1 - POCKET - G54)\nG21\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    let inch = "(OPERATION: Pocket1 - POCKET - G54)\nG20\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    // The project states inches, the program states millimeters.
    assert_eq!(
        rules_of(doc_with(json!({ "units": "in" })), Some((mm, "p.nc"))),
        ["PRJ-SET-06"]
    );
    // Matching units are clean, and so is a program that states none
    // (the control's default applies, and the project does not say what it is).
    assert!(rules_of(doc_with(json!({ "units": "in" })), Some((inch, "p.nc"))).is_empty());
    assert!(rules_of(doc_with(json!({})), Some((PROGRAM, "p.nc"))).is_empty());
    // A unit word the audit does not read states nothing.
    assert!(rules_of(doc_with(json!({ "units": "furlongs" })), Some((mm, "p.nc"))).is_empty());
}

#[test]
fn the_posted_program_number_must_match_the_projects() {
    let o1 = "O0001 (POCKET1)\n(OPERATION: Pocket1 - POCKET - G54)\nG21\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    let o7 = "O0007 (POCKET1)\n(OPERATION: Pocket1 - POCKET - G54)\nG21\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    let doc = doc_with(json!({ "program": { "number": 7 } }));
    assert_eq!(rules_of(doc, Some((o1, "p.nc"))), ["PRJ-DOC-02"]);
    // The same number posted is clean, and a project that states none
    // (the post then writes O0001) states nothing to compare.
    let same = doc_with(json!({ "program": { "number": 7 } }));
    assert!(rules_of(same, Some((o7, "p.nc"))).is_empty());
    assert!(rules_of(doc_with(json!({})), Some((o1, "p.nc"))).is_empty());
}

#[test]
fn an_operation_section_without_its_comment_is_reported() {
    let bare = "(OPERATION: Pocket1)\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    assert_eq!(
        rules_of(doc_with(json!({})), Some((bare, "p.nc"))),
        ["PRJ-DOC-03"]
    );
    // The catalog's own shape - name, type and work offset - is clean.
    assert!(rules_of(doc_with(json!({})), Some((PROGRAM, "p.nc"))).is_empty());
}
