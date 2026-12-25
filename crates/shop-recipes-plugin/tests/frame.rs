//! The frame: lengths as they are typed, SolidCraft's replies as they are judged, the manifest and
//! the rules of the source files. CamCraftLabs#1297.

use serde_json::{Value, json};
use shop_recipes_plugin::length::{Length, Unit, number, parse};
use shop_recipes_plugin::thing::Pair;
use shop_recipes_plugin::{check, manifest, panel, text, things};
use std::fs;
use std::path::{Path, PathBuf};

const HERE: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn a_length_is_read_as_people_type_it() {
    let mm = |mm| Some(Length { mm, unit: Unit::Mm });
    let inch = |x: f64| {
        Some(Length {
            mm: x * 25.4,
            unit: Unit::Inch,
        })
    };
    for (typed, want) in [
        (json!(2), mm(2.0)),
        (json!("2"), mm(2.0)),
        (json!(" 2.5 mm "), mm(2.5)),
        (json!("1/8 in"), inch(0.125)),
        (json!("1 1/2\""), inch(1.5)),
        (json!("0.125in"), inch(0.125)),
    ] {
        assert_eq!(parse(&typed), want, "{typed}");
    }
    for bad in [
        json!(""),
        json!("mm"),
        json!("-2 mm"),
        json!(-2),
        json!("1/0 in"),
        json!("1 2 mm"),
        json!("1/2 1/2 in"),
        json!("2 cm"),
        json!("nan"),
        json!("inf"),
        json!(null),
        json!([2]),
    ] {
        assert_eq!(parse(&bad), None, "{bad}");
    }
}

#[test]
fn a_length_is_printed_without_empty_decimals() {
    assert_eq!(number(-0.0001, 2), "0");
    assert_eq!(number(100.0, 0), "100");
    assert_eq!(Unit::Mm.show(2.5), "2.5 mm");
    assert_eq!(Unit::Inch.show(3.175), "0.125 in");
    assert_eq!(Unit::Inch.expression(25.4 / 3.0), "0.33333333 in");
}

fn pair() -> Pair {
    Pair {
        a: "A",
        b: "B",
        gap: 0.5,
    }
}

#[test]
fn only_a_reply_that_answers_the_question_passes() {
    let good =
        json!({"overlaps": [], "near": [{"distance_mm": 0.5}], "unchecked_count": 0, "bodies": 2});
    assert_eq!(check::clearance(&good, &pair(), "0"), Ok(0.5));
    let with = |k: &str, v: Value| {
        let mut r = good.clone();
        r[k] = v;
        check::clearance(&r, &pair(), "45 deg")
    };
    assert_eq!(
        with("near", json!([])),
        Ok(1.0),
        "nothing within twice the gap"
    );
    for (k, v) in [
        ("overlaps", json!([{}])),
        ("near", json!([{"distance_mm": 0.4}])),
        ("near", json!([{}])),
        ("near", Value::Null),
        ("unchecked_count", json!(1)),
        ("unchecked_count", Value::Null),
        ("bodies", json!(1)),
    ] {
        let e = with(k, v.clone()).expect_err("must fail");
        assert!(e.contains("45 deg") && !e.contains('{'), "{k} {v}: {e}");
    }
    assert!(check::clearance(&json!({}), &pair(), "0").is_err());
}

#[test]
fn a_body_with_another_volume_or_none_fails() {
    let want = vec![("Leaf A".to_string(), 1000.0)];
    let reply = |v: Value| json!({"bodies": [{"name": "Leaf A", "volume_mm3": v}]});
    assert_eq!(check::volumes(&reply(json!(1000.05)), &want), Ok(()));
    for bad in [
        reply(json!(1000.2)),
        reply(Value::Null),
        json!({"bodies": []}),
        json!({}),
    ] {
        assert!(check::volumes(&bad, &want).is_err(), "{bad}");
    }
}

#[test]
fn a_design_with_the_parameters_is_seen() {
    let list = json!({"parameters": [{"name": "size"}, {"name": "hinge_pin"}]});
    assert!(check::has_prefix(&list, "hinge_"));
    assert!(!check::has_prefix(&list, "stay_"));
}

#[test]
fn the_manifest_asks_for_one_folder_to_write_to_and_nothing_else() {
    let m = manifest::manifest("0.1.0");
    assert_eq!(m["id"], "shop-recipes");
    assert_eq!(
        m["runtime"]["permissions"],
        json!({"files": [{"name": manifest::PAGE_GRANT, "read": false, "write": true}]})
    );
    let description = m["description"].as_str().expect("description");
    assert!(description.len() <= 240 && !description.contains('\n'));
    assert_eq!(m["runtime"]["ui"], panel::declarations());
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), things::ALL.len());
    // Each command that a recipe draws with is one that the manifest names.
    let allowed: Vec<&str> = m["runtime"]["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let cases: Value =
        serde_json::from_str(include_str!("../ci/design-cases.json")).expect("cases");
    let hinge = things::find("hinge").expect("the hinge");
    for c in cases.as_array().expect("a list") {
        let plan = (hinge.plan)(&c["form"]).expect("a plan");
        for (command, _) in &plan.script {
            assert!(allowed.contains(command), "{command}");
        }
        let motion = plan.motion.expect("a movement");
        let calls = plan.script.len() + 12 + (motion.values.len() + 1) * (motion.pairs.len() + 1);
        assert!(calls as u64 <= manifest::HOST_CALLS, "{calls}");
    }
}

#[test]
fn the_sections_of_a_form_stay_together_in_the_order_solidcraft_shows() {
    // SolidCraft shows the fields in the order of their names (v0.68.0).
    for thing in things::ALL {
        let form = (thing.form)();
        let mut fields: Vec<(&String, &Value)> = form.as_object().expect("a form").iter().collect();
        fields.sort_by_key(|(name, _)| name.as_str());
        let mut sections: Vec<&str> = fields
            .iter()
            .map(|(_, f)| f["x-solidcraft-section"].as_str().unwrap_or(""))
            .collect();
        sections.dedup();
        let mut once = sections.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), sections.len(), "{}: {sections:?}", thing.id);
        assert_eq!(sections[0], "", "the sizes come first");
        for (name, f) in fields {
            assert!(
                f["title"]
                    .as_str()
                    .is_some_and(|x| x.contains(' ') || x == "Material"),
                "{name}"
            );
        }
    }
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("a folder").flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every string literal of the crate's code.
fn literals() -> Vec<String> {
    let mut paths = Vec::new();
    files(&Path::new(HERE).join("src"), &mut paths);
    paths
        .iter()
        .map(|p| fs::read_to_string(p).expect("a file"))
        .flat_map(|t| t.split('"').map(String::from).collect::<Vec<_>>())
        .collect()
}

#[test]
fn every_text_of_the_catalogs_is_used_and_no_key_is_there_twice() {
    let code = literals();
    let ids: Vec<&str> = things::ALL.iter().map(|t| t.id).collect();
    let mut count = 0;
    for (owner, catalog) in text::catalogs() {
        let keys: Value = serde_json::from_str(catalog).expect("a catalog");
        for key in keys.as_object().expect("an object").keys() {
            count += 1;
            assert_eq!(
                ids.contains(&key.split('.').next().unwrap_or("")),
                owner != "frame",
                "{key}"
            );
            // The code names a key whole, or without the parts that it adds itself.
            let mut names = vec![key.clone()];
            for start in ids.iter().flat_map(|id| {
                ["", "step.", "way.", "field.", "ways."].map(|p| format!("{id}.{p}"))
            }) {
                if let Some(rest) = key.strip_prefix(&start) {
                    names.push(rest.to_string());
                    names.extend(
                        [".name", ".title", ".good", ".bad"]
                            .iter()
                            .filter_map(|end| rest.strip_suffix(end).map(String::from)),
                    );
                }
            }
            assert!(
                names.iter().any(|n| code.contains(n)),
                "{key} is used nowhere"
            );
        }
    }
    assert_eq!(count, text::catalog().len(), "a key is in two catalogs");
}

#[test]
fn files_are_short_and_say_where_they_come_from() {
    let mut paths = Vec::new();
    for dir in ["src", "tests"] {
        files(&Path::new(HERE).join(dir), &mut paths);
    }
    for p in paths {
        let t = fs::read_to_string(&p).expect("a file");
        assert!(t.lines().count() < 400, "{}", p.display());
        if p.starts_with(Path::new(HERE).join("src")) {
            assert!(t.contains("Provenance:"), "{}", p.display());
        }
    }
}

#[test]
fn a_place_that_cannot_be_measured_is_measured_beside_it_inside_the_movement() {
    assert!(check::measured(&json!({"unchecked_count": 0})));
    assert!(!check::measured(&json!({"unchecked_count": 1})));
    assert!(
        !check::measured(&json!({})),
        "no answer is not a measured gap"
    );
    assert_eq!(check::beside(45.0, 180.0), [44.5, 45.5, 44.0, 46.0]);
    assert_eq!(check::beside(0.0, 180.0), [0.5, 1.0]);
    assert_eq!(check::beside(180.0, 180.0), [179.5, 179.0]);
}
