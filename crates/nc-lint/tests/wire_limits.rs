//! The wire EDM machine limits of `machines/wire-edm/` (CamCraftLabs#590): every file loads,
//! every value names a document and a page or says "no source found", and the values are the
//! ones the cited pages give (docs/decisions/590-wedm-limits-sources.md, 590-wedm-limits-data.md).

use std::path::PathBuf;

use nc_lint::wire_limits::{DocKind, WireMachine, load_dir};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn all() -> Vec<(String, WireMachine)> {
    load_dir(&root().join("machines/wire-edm")).expect("machines/wire-edm loads")
}

fn get(id: &str) -> WireMachine {
    all()
        .into_iter()
        .find(|(i, _)| i == id)
        .map(|(_, m)| m)
        .unwrap_or_else(|| panic!("machines/wire-edm/{id}.toml"))
}

/// Every model that the first decision file lists, with its limits or as "no source found".
#[test]
fn every_model_of_the_decision_has_a_file() {
    let ids: Vec<String> = all().into_iter().map(|(i, _)| i).collect();
    for id in [
        "sodick-a320d",
        "sodick-a530d",
        "sodick-ap350",
        "sodick-ap500",
        "sodick-a325",
        "sodick-aq400l",
        "sodick-aq600l",
        "sodick-ad360l",
        "robofil-190",
        "robofil-290p",
        "robofil-310p",
        "robofil-510p",
        "robofil-290f",
        "robofil-310f",
        "robofil-510f",
        "robofil-330f",
        "robofil-240",
        "robofil-440",
        "robofil-240sl",
        "robofil-440sl",
        "robofil-240cc",
        "robofil-440cc",
        "robofil-380",
        "robofil-x90",
        "charmilles-fi-x40",
    ] {
        assert!(ids.iter().any(|i| i == id), "no file for {id}");
    }
}

#[test]
fn control_ids_name_a_fact_file() {
    for (id, m) in all() {
        if let Some(c) = &m.control {
            let f = root().join(format!("data/ncfacts/{c}.jsonl"));
            assert!(f.is_file(), "{id}: control `{c}` has no {}", f.display());
        }
    }
}

#[test]
fn the_control_range_is_not_the_machine_limit() {
    // The ROBOFIL control accepts a 45 deg taper word; the 240 cuts 30 deg without the kit.
    let m = get("robofil-240");
    let std: Vec<f64> = m.taper.standard.iter().map(|l| l.deg).collect();
    assert_eq!(std, vec![30.0]);
    assert_eq!(m.taper.standard[0].page, "2.5");
    let kit = m
        .taper
        .other
        .iter()
        .find(|l| l.deg == 45.0)
        .expect("the 45 deg kit");
    assert!(kit.setup.as_deref().unwrap_or("").contains("kit"));
    assert_eq!(m.max_part_height.as_ref().map(|h| h.value), Some(220.0));
    assert_eq!(
        get("robofil-440").max_part_height.map(|h| h.value),
        Some(400.0)
    );
}

#[test]
fn sodick_mark_values() {
    let m = get("sodick-a320d");
    assert_eq!(m.units, "inch");
    assert_eq!(m.travel.u.plus_minus, Some(0.98));
    assert_eq!(m.travel.u.page.as_deref(), Some("8-2"));
    assert!(m.travel.x.no_source.is_some() && m.travel.v.no_source.is_some());
    assert_eq!(m.taper.standard[0].deg, 30.0);
    let f = m.taper.formula.as_ref().expect("formula");
    assert_eq!((f.offset, f.page.as_str()), (0.8, "8-2"));
    // The manual disagrees with itself on the 6 mm nozzle (12 deg p. 1-3, 10 deg p. 8-14).
    let six = m
        .taper
        .other
        .iter()
        .find(|l| l.setup.as_deref() == Some("6 mm flushing nozzle"))
        .expect("6 mm nozzle");
    assert_eq!((six.deg, six.page.as_str()), (10.0, "8-14"));
    assert_eq!(get("sodick-ap500").travel.u.plus_minus, Some(1.38));
    assert_eq!(get("sodick-a325").travel.u.plus_minus, Some(1.55));
    let ln = get("sodick-aq600l");
    assert_eq!(
        (ln.taper.standard[0].deg, ln.taper.standard[0].page.as_str()),
        (15.0, "65")
    );
    assert!(ln.travel.u.no_source.is_some());
}

#[test]
fn robofil_travels_and_heights() {
    let m = get("robofil-290p");
    let t = &m.travel;
    let got: Vec<Option<f64>> = [&t.x, &t.y, &t.z, &t.u, &t.v]
        .iter()
        .map(|a| a.stroke())
        .collect();
    let want = [400.0, 250.0, 200.0, 400.0, 250.0].map(Some).to_vec();
    assert_eq!(got, want);
    assert_eq!(t.x.page.as_deref(), Some("6.17"));
    assert_eq!(
        (m.taper.standard[0].deg, m.taper.standard[0].height),
        (30.0, Some(200.0))
    );
    let s = &get("robofil-190").taper.standard[0];
    assert_eq!((s.deg, s.height), (10.0, Some(100.0)));
    for id in ["robofil-380", "robofil-x90", "charmilles-fi-x40"] {
        let m = get(id);
        assert!(
            m.taper.standard.is_empty() && m.taper.standard_no_source.is_some(),
            "{id}"
        );
        assert!(m.travel.x.no_source.is_some(), "{id}");
    }
}

#[test]
fn maker_spec_values_keep_their_kind() {
    let m = get("fanuc-robocut-c400ic");
    assert!(m.documents.values().all(|d| d.kind == DocKind::MakerSpec));
    assert_eq!(m.travel.u.stroke(), Some(120.0));
    assert_eq!(
        (m.taper.standard[0].deg, m.taper.standard[0].height),
        (30.0, Some(80.0))
    );
    let mv = get("mitsubishi-mv1200r");
    let pairs: Vec<(f64, Option<f64>)> = mv
        .taper
        .standard
        .iter()
        .map(|l| (l.deg, l.height))
        .collect();
    assert_eq!(pairs, vec![(15.0, Some(200.0)), (30.0, Some(87.0))]);
    assert!(
        get("robofil-290p")
            .documents
            .values()
            .all(|d| d.kind == DocKind::Manual)
    );
}

const GOOD: &str = r#"
model = "Test"
maker = "Test"
units = "mm"
[documents.m]
title = "Test manual 1"
kind = "manual"
[travel]
x = { value = 100.0, doc = "m", page = "1" }
y = { plus_minus = 50.0, doc = "m", page = "1" }
z = { no_source = "searched the manual" }
u = { no_source = "searched the manual" }
v = { no_source = "searched the manual" }
[taper]
standard = [{ deg = 30.0, doc = "m", page = "2" }]
"#;

fn bad(from: &str, to: &str) -> String {
    let t = GOOD.replace(from, to);
    assert_ne!(t, GOOD, "the replacement must change the text: {from}");
    WireMachine::from_toml(&t).expect_err(&format!("`{to}` must be refused"))
}

#[test]
fn a_good_file_loads() {
    let m = WireMachine::from_toml(GOOD).expect("loads");
    assert_eq!(m.travel.y.stroke(), Some(100.0));
}

#[test]
fn a_value_without_its_page_or_document_is_refused() {
    assert!(
        bad(
            r#"x = { value = 100.0, doc = "m", page = "1" }"#,
            "x = { value = 100.0 }"
        )
        .contains("doc")
    );
    assert!(
        bad(r#"doc = "m", page = "2""#, r#"doc = "q", page = "2""#).contains("unknown document")
    );
}

#[test]
fn a_missing_value_must_say_no_source() {
    // An axis left out is refused: "no source found" is written, never implied.
    assert!(bad(r#"v = { no_source = "searched the manual" }"#, "").contains("missing field"));
    let both = r#"z = { value = 1.0, no_source = "x", doc = "m", page = "1" }"#;
    assert!(bad(r#"z = { no_source = "searched the manual" }"#, both).contains("exactly one"));
    assert!(bad(r#"standard = [{ deg = 30.0, doc = "m", page = "2" }]"#, "").contains("taper"));
}

#[test]
fn nonsense_values_and_paths_are_refused() {
    assert!(bad("deg = 30.0", "deg = 95.0").contains("between 0 and 90"));
    assert!(bad("value = 100.0", "value = -1.0").contains("positive"));
    assert!(bad(r#"title = "Test manual 1""#, r#"title = "manual.pdf""#).contains("path"));
    assert!(bad(r#"units = "mm""#, r#"units = "m""#).contains("units"));
    assert!(bad(r#"maker = "Test""#, "maker = \"Test\"\nspeed = 1").contains("unknown field"));
}
