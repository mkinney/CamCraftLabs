//! Matching the faces of the analysis to SolidCraft's `model.faces`, the row ids of the panel and
//! the `select.set` parameters a click makes.

use machinability::Settings;
use machinability::brep::Brep;
use machinability_plugin::faces::{ScFace, centroid, label, match_faces, parse_model_faces};
use machinability_plugin::report::{MAX_ROW_FACES, parse_row};
use machinability_plugin::{body_names, rate, select_params};
use serde_json::{Value, json};

fn part(name: &str) -> (String, Brep) {
    let dir = format!("{}/../../data/machinability", env!("CARGO_MANIFEST_DIR"));
    let step = std::fs::read_to_string(format!("{dir}/solidcraft/{name}.step")).expect("step");
    let brep = machinability_web::step::read(&step).expect("read");
    (step, brep)
}

/// A `model.faces` reply that describes the faces of `b`, listed in the order `order` gives.
fn model_faces(b: &Brep, order: &[usize]) -> Value {
    let faces: Vec<Value> = order
        .iter()
        .enumerate()
        .map(|(index, &k)| {
            let f = &b.faces[k];
            let mut v = json!({"index": index, "name": format!("F{k}"), "exact": true,
                "area": f.area * 1.001, "centroid": centroid(f),
                "plane_normal": if f.kind == "plane" { json!(f.normal) } else { Value::Null },
                "point": null, "surface_type": f.kind});
            if let Some(r) = f.radius {
                v["cylinder"] = json!({"origin": f.origin, "axis": f.axis, "radius": r});
            }
            v
        })
        .collect();
    json!({"body": "Body1", "faces": faces})
}

#[test]
fn every_face_is_found_in_any_order() {
    for p in ["deep_hole", "undercut", "three_setups", "thin_tube"] {
        let (_, b) = part(p);
        let mut order: Vec<usize> = (0..b.faces.len()).collect();
        order.reverse();
        order.rotate_left(3);
        let sc = parse_model_faces(0, &model_faces(&b, &order));
        assert_eq!(sc.len(), b.faces.len(), "{p}");
        let m = match_faces(&b, &sc);
        for (k, j) in m.iter().enumerate() {
            let j = j.unwrap_or_else(|| panic!("{p}: face {k} not matched"));
            assert_eq!(sc[j].name.as_deref(), Some(format!("F{k}").as_str()), "{p}");
        }
    }
}

#[test]
fn a_face_of_another_size_or_kind_is_not_matched() {
    let (_, b) = part("deep_hole");
    let order: Vec<usize> = (0..b.faces.len()).collect();
    let mut reply = model_faces(&b, &order);
    reply["faces"][0]["area"] = json!(b.faces[0].area * 1.5);
    let kind = if b.faces[1].kind == "plane" {
        "cylinder"
    } else {
        "plane"
    };
    reply["faces"][1]["surface_type"] = json!(kind);
    let m = match_faces(&b, &parse_model_faces(0, &reply));
    assert_eq!(m[0], None);
    assert_eq!(m[1], None);
    assert!(m[2..].iter().all(Option::is_some));
}

#[test]
fn faces_with_missing_fields_are_left_out() {
    let reply = json!({"faces": [
        {"index": 0, "area": 1.0, "centroid": [0, 0, 0], "surface_type": "plane"},
        {"index": 1, "area": 1.0, "surface_type": "plane"},
        {"index": 2, "centroid": [0, 0], "area": 1.0, "surface_type": "plane"}
    ]});
    let sc = parse_model_faces(3, &reply);
    assert_eq!(sc.len(), 1);
    assert_eq!((sc[0].body, sc[0].index, sc[0].name.clone()), (3, 0, None));
    assert!(parse_model_faces(0, &Value::Null).is_empty());
}

#[test]
fn labels_name_the_face_and_its_body() {
    let f = |name: Option<&str>| ScFace {
        body: 1,
        index: 7,
        name: name.map(String::from),
        kind: "plane".into(),
        area: 1.0,
        centroid: [0.0; 3],
        normal: None,
        radius: None,
    };
    let two = ["A".to_string(), "B".to_string()];
    assert_eq!(label(&[f(Some("F7:top"))], &two, Some(0), 3), "B F7:top");
    assert_eq!(label(&[f(Some("F7:top"))], &two[1..], Some(0), 3), "F7:top");
    assert_eq!(label(&[f(None)], &two, Some(0), 3), "B face 7");
    assert_eq!(label(&[], &two, None, 3), "face 3");
}

#[test]
fn a_finding_row_selects_its_faces() {
    let (step, b) = part("deep_hole");
    let order: Vec<usize> = (0..b.faces.len()).collect();
    let r = rate(
        &step,
        &Settings::default(),
        &["Part".into()],
        &[model_faces(&b, &order)],
    )
    .expect("rate");
    assert_eq!(r.reply["faces_named"], r.reply["faces"]);
    // The shop report of Export report names the faces as the reply does (CamCraftLabs#574).
    let report = r.report.to_markdown();
    assert!(
        report.starts_with("# Machinability report: Part\n"),
        "{report}"
    );
    let first = r.reply["findings"][0]["faces"][0]
        .as_str()
        .expect("face name");
    assert!(report.contains(&format!("   - Faces: {first}")), "{report}");
    let ids: Vec<String> = r.reply["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["row"].as_str().map(String::from))
        .collect();
    assert_eq!(ids.len(), 2);
    for (n, id) in ids.iter().enumerate() {
        assert!(id.starts_with(&format!("{}|", n + 1)), "{id}");
    }
    // Every row of the panel's list (rules, groups and places) and of its table selects faces.
    let list = machinability_plugin::list::rows(&r.model, &Default::default());
    let rows: Vec<String> = list
        .iter()
        .chain(r.cells.iter().filter(|(p, _)| p.starts_with("/overview/")))
        .filter(|(p, _)| p.ends_with("/id"))
        .map(|(_, c)| match c {
            machinability_plugin::report::Cell::Text(t) => t.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    for id in ids.iter().chain(&rows) {
        let picks = parse_row(id).expect("row");
        assert!(!picks.is_empty() && picks.len() <= MAX_ROW_FACES, "{id}");
        let sel = select_params(id, &["Part".into()]).expect("select");
        assert_eq!(sel["items"][0]["type"], "face");
        assert_eq!(sel["items"][0]["body"], "Part");
        assert_eq!(sel["items"].as_array().map(Vec::len), Some(picks.len()));
    }
    assert!(rows.iter().any(|id| id.starts_with('r')), "{rows:?}");
    // Each finding names its faces by SolidCraft's names.
    for f in r.reply["findings"].as_array().expect("findings") {
        let faces = f["faces"].as_array().expect("faces");
        assert!(!faces.is_empty());
        assert!(
            faces
                .iter()
                .all(|n| n.as_str().is_some_and(|n| n.starts_with('F')))
        );
    }
}

#[test]
fn bad_rows_are_refused_with_a_reason() {
    assert_eq!(parse_row("3|").expect("row"), vec![]);
    assert_eq!(parse_row("2|0.4,1.9").expect("row"), vec![(0, 4), (1, 9)]);
    for bad in ["x", "1", "a|0.1", "1|0", "1|0.x"] {
        let e = parse_row(bad).expect_err(bad);
        assert!(e.contains("rate the design again"), "{e}");
    }
    let e = select_params("1|", &["A".into()]).expect_err("no faces");
    assert!(e.contains("names them instead"), "{e}");
    let e = select_params("1|2.0", &["A".into()]).expect_err("no body 2");
    assert!(e.contains("has changed since it was rated"), "{e}");
}

#[test]
fn body_names_come_from_the_measure_reply() {
    let reply = json!({"body_count": 2, "bodies": [{"name": "Base", "definition": "Base"}, {"name": "Lid"}]});
    assert_eq!(body_names(&reply), ["Base", "Lid"]);
    assert!(body_names(&json!({})).is_empty());
}
