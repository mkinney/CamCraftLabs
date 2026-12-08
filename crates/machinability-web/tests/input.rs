//! Bad and unusual input gives a clean answer: an error in the JSON, never a panic.

use machinability_web::{analyze_json, step};
use serde_json::Value;

fn part(name: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn answer(step_text: &str, options: &str) -> Value {
    serde_json::from_str(&analyze_json("x.step", step_text, options)).expect("the answer is JSON")
}

fn error_of(step_text: &str, options: &str) -> String {
    let a = answer(step_text, options);
    assert_eq!(a["ok"], false, "{a}");
    a["error"].as_str().unwrap_or_default().to_string()
}

#[test]
fn not_a_step_file_is_refused_cleanly() {
    assert!(error_of("", "").contains("not a STEP file"));
    assert!(error_of("G0 X1 Y2\nM30\n", "").contains("not a STEP file"));
    assert!(
        error_of("ISO-10303-21;\nHEADER;\nENDSEC;\nEND-ISO-10303-21;\n", "")
            .contains("not a STEP file")
    );
    let cut = part("clean");
    let half = &cut[..cut.len() / 2];
    assert!(!error_of(half, "").is_empty());
    let garbage =
        "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = ((((;\nENDSEC;\nEND-ISO-10303-21;\n";
    assert!(!error_of(garbage, "").is_empty());
}

#[test]
fn a_file_without_a_solid_is_refused_cleanly() {
    let text = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('x'),'2;1');\nFILE_NAME('x','2026-01-01T00:00:00',(''),(''),'','','');\n\
                FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n#1 = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n";
    let e = error_of(text, "");
    assert!(e.contains("no solid"), "{e}");
}

#[test]
fn bad_options_are_refused_cleanly() {
    let text = part("clean");
    assert!(error_of(&text, "{\"directions\":\"+q\"}").contains("axis"));
    assert!(error_of(&text, "{\"tool_min_radius\":-1}").contains("tool radius"));
    assert!(error_of(&text, "{\"nope\":1}").contains("options"));
    assert!(error_of(&text, "{\"stock\":[10,0,5]}").contains("stock"));
    assert!(error_of(&text, "{\"travel\":[10,5]}").contains("options"));
    assert!(error_of(&text, "not json").contains("options"));
}

#[test]
fn options_reach_the_analysis() {
    let text = part("three_setups");
    let six = answer(&text, "");
    assert_eq!(six["analysis"]["setups"], 3);
    // From +Z alone the side pockets are out of reach.
    let top = answer(&text, "{\"directions\":\"3axis\"}");
    assert_eq!(top["ok"], true);
    let rules: Vec<&str> = top["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(rules.contains(&"MACH-UNDERCUT"), "{rules:?}");
    // A stock block smaller than the part (60 x 40 x 30 mm).
    let small = answer(&text, "{\"stock\":[50,50,50],\"travel\":[500,400,300]}");
    let rules: Vec<&str> = small["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(
        rules.contains(&"MACH-STOCK") && !rules.contains(&"MACH-TRAVEL"),
        "{rules:?}"
    );
}

#[test]
fn an_inch_file_is_scaled_to_millimetres() {
    let mm = part("deep_hole");
    let inch = mm.replace(
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )",
        "( CONVERSION_BASED_UNIT('INCH',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    assert_ne!(mm, inch, "the unit entity was not found");
    assert_eq!(step::unit_scale(&inch), 25.4);
    let (a, b) = (
        step::read(&mm).expect("mm"),
        step::read(&inch).expect("inch"),
    );
    let ((alo, ahi), (blo, bhi)) = (a.bbox(), b.bbox());
    for k in 0..3 {
        let (sa, sb) = (ahi[k] - alo[k], bhi[k] - blo[k]);
        assert!(
            (sb - 25.4 * sa).abs() < 1e-6 * sb,
            "axis {k}: {sb} vs 25.4 x {sa}"
        );
    }
    let want = a.volume * 25.4f64.powi(3);
    assert!(
        (b.volume - want).abs() < 1e-3 * want,
        "volume {} vs {want}",
        b.volume
    );
}

#[test]
fn the_answer_carries_the_mesh_and_the_marks() {
    let a = answer(&part("sharp_corner"), "");
    assert_eq!(a["ok"], true);
    let faces = a["faces"].as_array().expect("faces");
    assert_eq!(faces.len(), 11);
    for f in faces {
        let (p, t) = (f["p"].as_array().expect("p"), f["t"].as_array().expect("t"));
        assert!(p.len() % 3 == 0 && t.len() % 3 == 0 && !t.is_empty());
        assert!(
            t.iter()
                .all(|i| (i.as_u64().unwrap_or(u64::MAX) as usize) < p.len() / 3)
        );
    }
    let marks = a["analysis"]["marks"].as_array().expect("marks");
    assert_eq!(marks.len(), 4);
    assert!(
        marks
            .iter()
            .all(|m| !m["faces"].as_array().expect("faces").is_empty())
    );
}
