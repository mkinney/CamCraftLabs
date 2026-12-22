//! Tidy history (CamCraftLabs#989): names from the body a step makes or changes, one folder per
//! run of steps of one body, warnings in plain words, and the record and check of an Apply.

use make_parametric_plugin::tidy::{self, MAX_TIDY};
use make_parametric_plugin::tidy_check::{self, record, same_bodies, signature};
use serde_json::{Value, json};

/// A `document.inspect` reply (summary timeline, bodies listed) of two bodies, Table and Leg,
/// whose steps jump between them, and its `timeline.inspect` replies.
fn design() -> (Value, Vec<Value>) {
    let doc = json!({
        "timeline": [
            {"id": 1, "name": "Box1", "type": "BoxFeature"},
            {"id": 2, "name": "Sketch1", "type": "Sketch"},
            {"id": 3, "name": "Extrude1", "type": "ExtrudeFeature"},
            {"id": 4, "name": "Sketch2", "type": "Sketch"},
            {"id": 5, "name": "Extrude2", "type": "ExtrudeFeature"},
            {"id": 6, "name": "Edge round", "type": "FilletFeature"},
            {"id": 7, "name": "Cylinder1", "type": "CylinderFeature"},
            {"id": 8, "name": "Fillet2", "type": "FilletFeature"},
            {"id": 9, "name": "Plane1", "type": "ConstructionPlane"},
            {"id": 10, "name": "Extrude3", "type": "ExtrudeFeature",
             "warning": "the joined piece doesn't touch `Table`, so `Table` is now in 2 separate pieces"},
        ],
        "timeline_folders": [],
        "bodies": [{"name": "Table", "feature": 1}, {"name": "Leg", "feature": 7}],
    });
    let details = vec![
        json!({"id": 1, "definition": {"length": 40}}),
        json!({"id": 3, "definition": {"sketch": 2, "operation": "cut", "targets": ["Table"]}}),
        json!({"id": 5, "definition": {"sketch": "Sketch2", "operation": "join", "targets": ["Table"]}}),
        json!({"id": 6, "definition": {"body": "Table", "radius": 2}}),
        json!({"id": 7, "definition": {"radius": 5}}),
        json!({"id": 8, "definition": {"body": "Leg", "radius": 1}}),
        json!({"id": 10, "definition": {"operation": "join", "targets": ["Table"]}}),
    ];
    (doc, details)
}

#[test]
fn default_names_are_recognised_and_given_names_stay() {
    assert!(tidy::is_default_name("Extrude7", "ExtrudeFeature"));
    assert!(tidy::is_default_name("Sketch12", "Sketch"));
    assert!(tidy::is_default_name("Plane1", "ConstructionPlane"));
    assert!(tidy::is_default_name(
        "RectangularPattern2",
        "RectangularPatternFeature"
    ));
    assert!(!tidy::is_default_name("Edge round", "FilletFeature"));
    assert!(!tidy::is_default_name("Lid2", "ExtrudeFeature"));
    assert!(!tidy::is_default_name("Extrude", "ExtrudeFeature"));
    assert!(!tidy::is_default_name("Extrude 7", "ExtrudeFeature"));
    // Short names a user types are a part of a word, not the default: they stay (#1007 review).
    assert!(!tidy::is_default_name("E1", "ExtrudeFeature"));
    assert!(!tidy::is_default_name("S2", "Sketch"));
    assert!(!tidy::is_default_name("Ch1", "ChamferFeature"));
    assert!(!tidy::is_default_name("Fill2", "FilletFeature"));
    assert!(!tidy::is_default_name("Pla1", "ConstructionPlane"));
    assert!(tidy::is_default_name(
        "Rectangular1",
        "RectangularPatternFeature"
    ));
    assert!(tidy::is_default_name(
        "pattern3",
        "RectangularPatternFeature"
    ));
    assert_eq!(
        tidy::type_words("RectangularPatternFeature"),
        "rectangular pattern"
    );
}

#[test]
fn each_default_name_gets_its_body_and_word() {
    let (doc, details) = design();
    let plan = tidy::plan(&doc, &details);
    let names: Vec<(u64, &str)> = plan
        .renames
        .iter()
        .map(|r| (r.feature, r.to.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            (1, "Table, box 1"),
            (2, "Table, sketch 1"),
            (3, "Table, cut 1"),
            (4, "Table, sketch 2"),
            (5, "Table, extrude 1"),
            (7, "Leg, cylinder 1"),
            (8, "Leg, fillet 1"),
            (9, "Table, construction plane 1"),
            (10, "Table, extrude 2"),
        ]
    );
    // The name the user gave stays.
    assert!(plan.renames.iter().all(|r| r.feature != 6));
}

#[test]
fn a_run_of_steps_of_one_body_is_one_folder_and_a_jump_starts_another() {
    let (doc, details) = design();
    let plan = tidy::plan(&doc, &details);
    let folders: Vec<(&str, &[u64])> = plan
        .folders
        .iter()
        .map(|f| (f.name.as_str(), f.features.as_slice()))
        .collect();
    assert_eq!(
        folders,
        [
            ("Table", &[1, 2, 3, 4, 5, 6][..]),
            ("Leg", &[7, 8][..]),
            ("Table (2)", &[9, 10][..]),
        ]
    );
}

#[test]
fn a_design_with_folders_keeps_them_and_no_folder_spans_one() {
    let (mut doc, details) = design();
    doc["timeline_folders"] = json!([{"id": 99, "name": "Mine", "parent": null,
                                      "features": [3, 4], "joints": []}]);
    let plan = tidy::plan(&doc, &details);
    for f in &plan.folders {
        assert!(
            !f.features.contains(&3) && !f.features.contains(&4),
            "{f:?}"
        );
    }
    assert_eq!(plan.folders[0].features, [1, 2]);
    // Renames still apply inside the user's folder.
    assert!(plan.renames.iter().any(|r| r.feature == 3));
}

#[test]
fn a_new_folder_does_not_take_the_name_of_a_folder_the_user_has() {
    let (mut doc, details) = design();
    // The user's folder `table` holds a step outside the runs, so the runs are unchanged.
    doc["timeline"]
        .as_array_mut()
        .expect("timeline")
        .push(json!({"id": 11, "name": "Notes", "type": "Sketch"}));
    doc["timeline_folders"] = json!([{"id": 99, "name": "table", "parent": null,
                                      "features": [11], "joints": []}]);
    let plan = tidy::plan(&doc, &details);
    let names: Vec<&str> = plan.folders.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Table (2)", "Leg", "Table (3)"]);
}

#[test]
fn a_single_body_design_gets_names_but_no_folder() {
    let doc = json!({
        "timeline": [{"id": 1, "name": "Box1", "type": "BoxFeature"},
                     {"id": 2, "name": "Fillet1", "type": "FilletFeature"}],
        "bodies": [{"name": "Plate", "feature": 1}],
    });
    let details = vec![json!({"id": 2, "definition": {"body": "Plate"}})];
    let plan = tidy::plan(&doc, &details);
    assert!(plan.folders.is_empty());
    assert_eq!(plan.renames[1].to, "Plate, fillet 1");
}

#[test]
fn a_step_that_names_no_body_keeps_to_its_neighbours() {
    // Fillet1 names no body: it changes the box before it, not the one after it. Plane1 sets up
    // the step after it.
    let doc = json!({
        "timeline": [{"id": 1, "name": "Box1", "type": "BoxFeature"},
                     {"id": 2, "name": "Fillet1", "type": "FilletFeature"},
                     {"id": 3, "name": "Plane1", "type": "ConstructionPlane"},
                     {"id": 4, "name": "Box2", "type": "BoxFeature"}],
        "bodies": [{"name": "Table", "feature": 1}, {"name": "Leg", "feature": 4}],
    });
    let plan = tidy::plan(&doc, &[]);
    let to: Vec<&str> = plan.renames.iter().map(|r| r.to.as_str()).collect();
    assert_eq!(
        to,
        [
            "Table, box 1",
            "Table, fillet 1",
            "Leg, construction plane 1",
            "Leg, box 1"
        ]
    );
}

#[test]
fn rolled_back_and_imported_steps_are_left_alone() {
    let doc = json!({
        "timeline": [{"id": 1, "name": "Box1", "type": "BoxFeature"},
                     {"id": 2, "name": "Import1", "type": "ImportFeature"},
                     {"id": 3, "name": "Box2", "type": "BoxFeature", "rolled_back": true}],
        "bodies": [{"name": "A", "feature": 1}, {"name": "B", "feature": 2}],
    });
    let steps = tidy::steps(&doc);
    assert_eq!(tidy::inspect_calls(&steps), Ok(vec![json!({"feature": 1})]));
    let plan = tidy::plan(&doc, &[]);
    let renamed: Vec<u64> = plan.renames.iter().map(|r| r.feature).collect();
    assert_eq!(renamed, [1]);
}

#[test]
fn a_new_name_never_takes_the_name_of_another_step() {
    let doc = json!({
        "timeline": [{"id": 1, "name": "Box1", "type": "BoxFeature"},
                     {"id": 2, "name": "plate, fillet 2", "type": "FilletFeature"},
                     {"id": 3, "name": "Fillet1", "type": "FilletFeature"}],
        "bodies": [{"name": "Plate", "feature": 1}],
    });
    let details = vec![
        json!({"id": 2, "definition": {"body": "Plate"}}),
        json!({"id": 3, "definition": {"body": "Plate"}}),
    ];
    let plan = tidy::plan(&doc, &details);
    assert_eq!(
        plan.renames.last().map(|r| r.to.as_str()),
        Some("Plate, fillet 3")
    );
}

#[test]
fn the_joined_piece_warning_says_what_to_do() {
    let (doc, details) = design();
    let plan = tidy::plan(&doc, &details);
    assert_eq!(plan.warnings.len(), 1);
    let advice = plan.warnings[0].advice.as_deref().unwrap_or_default();
    assert!(
        advice.contains("Extrude3") && advice.contains("Table"),
        "{advice}"
    );
    assert!(advice.contains("does not change it"), "{advice}");
    let other = tidy_check::advice("Hole1", "the hole starts in the air");
    assert_eq!(other.advice, None);
    assert_eq!(other.warning, "the hole starts in the air");
}

#[test]
fn a_large_design_is_refused_with_its_count() {
    let rows: Vec<Value> = (1..=MAX_TIDY as u64 + 5)
        .map(|id| json!({"id": id, "name": format!("Box{id}"), "type": "BoxFeature"}))
        .collect();
    let steps = tidy::steps(&json!({"timeline": rows}));
    assert_eq!(tidy::inspect_calls(&steps), Err(MAX_TIDY + 5));
}

#[test]
fn the_record_is_for_one_design_and_one_timeline() {
    let (doc, details) = design();
    let plan = tidy::plan(&doc, &details);
    let sig = signature(&doc);
    let kept = record(&plan, &sig, Some("doc-1")).expect("record fits");
    let back = tidy_check::load(&kept, &sig, Some("doc-1")).expect("same design");
    assert_eq!(tidy_check::calls(&back), tidy_check::calls(&plan));
    assert!(tidy_check::load(&kept, &sig, Some("doc-2")).is_none());
    let mut changed = doc.clone();
    changed["timeline"][0]["name"] = json!("Top");
    assert!(tidy_check::load(&kept, &signature(&changed), Some("doc-1")).is_none());
    // Moving the timeline marker after the preview refuses the plan too (#1007 review).
    let mut marker = doc.clone();
    marker["timeline"][0]["rolled_back"] = json!(true);
    assert!(tidy_check::load(&kept, &signature(&marker), Some("doc-1")).is_none());
    // A step without the field is the same as one with `false`.
    let mut explicit = doc.clone();
    explicit["timeline"][0]["rolled_back"] = json!(false);
    assert_eq!(signature(&explicit), sig);
}

#[test]
fn an_apply_renames_first_then_makes_the_folders() {
    let (doc, details) = design();
    let calls = tidy_check::calls(&tidy::plan(&doc, &details));
    let commands: Vec<&str> = calls.iter().map(|(c, _)| *c).collect();
    assert_eq!(
        commands.iter().filter(|c| **c == "timeline.rename").count(),
        9
    );
    assert_eq!(&commands[9..], ["timeline.group"; 3]);
    assert_eq!(
        calls[9].1,
        json!({"name": "Table", "features": [1, 2, 3, 4, 5, 6]})
    );
}

#[test]
fn the_check_after_an_apply_wants_every_body_as_it_was() {
    let body = |name: &str, v: f64, x: f64| json!({"name": name, "volume_mm3": v, "bbox": {"min": [0.0, 0.0, 0.0], "max": [x, 10.0, 5.0]}});
    let before = json!({"bodies": [body("Table", 500.0, 10.0), body("Leg", 80.0, 2.0)]});
    let same = json!({"bodies": [body("Leg", 80.0, 2.0), body("Table", 500.0, 10.0)]});
    assert_eq!(same_bodies(&before, &same), Ok(()));
    let grown = json!({"bodies": [body("Table", 501.0, 10.0), body("Leg", 80.0, 2.0)]});
    assert!(same_bodies(&before, &grown).is_err());
    let moved = json!({"bodies": [body("Table", 500.0, 10.5), body("Leg", 80.0, 2.0)]});
    assert!(same_bodies(&before, &moved).is_err());
    let fewer = json!({"bodies": [body("Table", 500.0, 10.0)]});
    assert!(same_bodies(&before, &fewer).is_err());
}

#[test]
fn the_preview_rows_and_status_count_names_folders_and_warnings() {
    let (doc, details) = design();
    let plan = tidy::plan(&doc, &details);
    let status = tidy_check::preview_status(&plan);
    assert!(
        status.contains("9 new names, 3 folders, 1 warnings"),
        "{status}"
    );
    let rows = tidy_check::rows(&plan);
    assert_eq!(rows.len(), 9 + 3 + 1);
    assert_eq!(rows[0], ("Box1".into(), "new name: Table, box 1".into()));
    assert_eq!(rows[9], ("Table".into(), "new folder of 6 steps".into()));
    let reply = tidy_check::plan_json(&plan);
    assert_eq!(
        reply["renames"][0],
        json!({"feature": 1, "from": "Box1", "to": "Table, box 1"})
    );
}
