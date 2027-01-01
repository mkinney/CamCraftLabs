//! A fix writes no number over a size that a parameter drives (CamCraftLabs#1669, driven.rs). The
//! same through SolidCraft headless: sequence-tests/driven-*.json. Original tests.

use machinability_plugin::driven::{has_name, plain_radius};
use serde_json::json;

#[test]
fn a_number_with_its_unit_has_no_name() {
    for text in [
        "7",
        " 7.5 ",
        "7mm",
        "7 mm",
        "0.25 in",
        "1/4 in",
        "(1 + 2) mm",
        "2 * 3 mm",
        "1e3",
        "1e-3 in",
        "1.5E+1mm",
        "1/4\"",
        "",
    ] {
        assert!(!has_name(text), "{text}");
    }
}

#[test]
fn a_parameter_a_function_or_an_unknown_word_is_a_name() {
    for text in [
        "edgeSize",
        "_r",
        "edgeSize / 2",
        "2 * edgeSize",
        "7 mm + gap",
        "sqrt(2) * 3 mm",
        "m",
        "2 * m",
        "mm",
        "Größe",
        "e",
        "3 * e1",
        "4 parsec",
    ] {
        assert!(has_name(text), "{text}");
    }
}

#[test]
fn a_driven_radius_is_refused_with_its_expression() {
    let fillet = |radius| json!({"type": "fillet", "definition": {"radius": radius}});
    assert_eq!(plain_radius(&fillet(json!("4")), "Fillet1"), Ok(()));
    assert_eq!(plain_radius(&fillet(json!(4.0)), "Fillet1"), Ok(()));
    let why = plain_radius(&fillet(json!("pocketR / 2")), "Fillet1")
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("\"Fillet1\" is the expression \"pocketR / 2\""),
        "{why}"
    );
}
