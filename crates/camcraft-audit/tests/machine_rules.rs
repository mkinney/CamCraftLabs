//! Seeded faults for the rules that read the project's machine, its setups
//! and its posted program against the project: PRJ-TOOL-06 (tool number in
//! the machine's tool-table range), PRJ-FS-04 (rpm in the spindle range),
//! PRJ-FS-05 (feeds against the axis limits), PRJ-SET-05 (two setups at one
//! work offset, its severity reading the stop between setups), the
//! setup-aware PRJ-OPS-02, and the posted-program comparisons PRJ-SET-06,
//! PRJ-DOC-02 and PRJ-DOC-03.

use camcraft_audit::audit_project::audit;
use findings::Severity;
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
            "model": "Test", "spindle_min": 100.0, "spindle_max": 12000.0,
            "tool_count": 12, "max_tool_number": 12,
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
fn a_tool_number_outside_the_tool_table_is_reported() {
    let ids = rules_of(
        with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 20)]),
        None,
    );
    assert_eq!(ids, ["PRJ-TOOL-06"]);
    // A number the tool table holds is clean.
    assert!(
        rules_of(
            with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 12)]),
            None
        )
        .is_empty()
    );
    // A machine that states no tool-table maximum states nothing, whatever
    // its changer capacity (`tool_count`) is: the capacity counts the tools
    // the changer holds, it is not the number range.
    let mut doc = with_machine(vec![op("A", "EM6", 1200.0), tool("EM6", 20)]);
    doc["machine"]["machine"]
        .as_object_mut()
        .unwrap()
        .remove("max_tool_number");
    assert!(rules_of(doc, None).is_empty());
    // A project with no machine states nothing.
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
fn the_work_offset_conflict_is_a_note_when_the_post_stops_between_setups() {
    fn doc_with_between(between: Option<&str>) -> Value {
        let mut entities = vec![op("A", "EM6", 1200.0), tool("EM6", 1), stock()];
        entities.push(setup("S1", [0.0, 0.0, 0.0], "G54"));
        entities.push(setup("S2", [10.0, 0.0, 0.0], "G54"));
        let mut doc = json!({ "version": 88, "entities": entities });
        if let Some(word) = between {
            doc["post_options"]["between_setups"] = json!(word);
        }
        doc
    }
    let severities = |doc: Value| {
        audit(&doc.to_string(), "p.camproj", None)
            .unwrap()
            .into_iter()
            .filter(|f| f.rule_id == "PRJ-SET-05")
            .map(|f| f.severity)
            .collect::<Vec<_>>()
    };
    // CamCraft's post pauses between setups by default (M0), and
    // `optional-stop` stops there too (M1): at the stop the operator
    // re-clamps and can set the work offset again, so the conflict is a
    // note.
    assert_eq!(severities(doc_with_between(None)), [Severity::Note]);
    assert_eq!(
        severities(doc_with_between(Some("pause"))),
        [Severity::Note]
    );
    assert_eq!(
        severities(doc_with_between(Some("optional-stop"))),
        [Severity::Note]
    );
    // `continue` runs the whole program into the next setup with no stop:
    // the second setup's coordinates cut against an origin that is not its
    // own - a refusal.
    assert_eq!(
        severities(doc_with_between(Some("continue"))),
        [Severity::WillFail]
    );
    // One file per setup never shares a program: the rule stays off.
    assert!(severities(doc_with_between(Some("file-per-setup"))).is_empty());
}

#[test]
fn two_setups_at_one_offset_naming_work_offsets_at_different_translations() {
    // The setups sit identically themselves and pick the same word; the
    // difference is in the two work-offset entities they name (the seeded
    // fault for this branch: compare the entities' translations, never the
    // names alone).
    let mut entities = vec![op("A", "EM6", 1200.0), tool("EM6", 1), stock()];
    entities.push(json!({ "name": "WCS1", "kind": "wcs", "translation": [0.0, 0.0, 0.0] }));
    entities.push(json!({ "name": "WCS2", "kind": "wcs", "translation": [5.0, 0.0, 0.0] }));
    let mut s1 = setup("S1", [0.0, 0.0, 0.0], "G54");
    s1["setup"]["wcs"] = json!("WCS1");
    let mut s2 = setup("S2", [0.0, 0.0, 0.0], "G54");
    s2["setup"]["wcs"] = json!("WCS2");
    entities.push(s1);
    entities.push(s2);
    let mut doc = json!({ "version": 88, "entities": entities });
    assert_eq!(rules_of(doc.clone(), None), ["PRJ-SET-05"]);
    // The same translation in both entities is clean: the setups then sit
    // the same however they are named.
    doc["entities"][4]["translation"] = json!([0.0, 0.0, 0.0]);
    assert!(rules_of(doc, None).is_empty());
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

#[test]
fn a_shorter_operation_name_does_not_take_a_longer_names_section() {
    let entities = vec![
        op("Pocket", "EM6", 600.0),
        op("Pocket - Deep", "EM6", 600.0),
        tool("EM6", 1),
        stock(),
    ];
    let doc = json!({ "version": 88, "entities": entities });
    // The program posts only the longer operation's section: the shorter
    // operation's cut is missing (PRJ-NC-01), and the section is the longer
    // operation's own, so its comment check stays clean.
    let prog =
        "(OPERATION: Pocket - Deep - POCKET - G54)\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    assert_eq!(rules_of(doc.clone(), Some((prog, "p.nc"))), ["PRJ-NC-01"]);
    // Both operations posted: clean.
    let both = "(OPERATION: Pocket - POCKET - G54)\n(OPERATION: Pocket - Deep - POCKET - G54)\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    assert!(rules_of(doc, Some((both, "p.nc"))).is_empty());
}

#[test]
fn an_empty_comment_after_the_dash_is_reported_as_a_missing_comment() {
    // The post writes "name - comment"; an empty comment leaves "name -".
    // The reader trims it to the name, so the comment check reports it.
    let prog = "(OPERATION: Pocket1 - )\nG00 X0. Y0. Z5.\nG01 X5. Y0. Z5. F600.\n";
    assert_eq!(
        rules_of(doc_with(json!({})), Some((prog, "p.nc"))),
        ["PRJ-DOC-03"]
    );
}
