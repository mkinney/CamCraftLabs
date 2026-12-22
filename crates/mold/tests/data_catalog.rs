//! Exact value-table messages survive catalog extraction (CamCraftLabs#711).
//! Provenance: our own pre-catalog diagnostics and synthetic temperature rows.
use mold::data::{Row, check_table, parse_table, pour_check};

fn row(name: &str, key: &str, temperature: f64) -> Row {
    serde_json::from_value(serde_json::json!({
        "name": name, "kind": "metal", "values": {
            key: {"max": temperature, "unit": "C", "checked": true}
        }
    }))
    .expect("synthetic row")
}

#[test]
fn pour_refusals_keep_names_and_whole_degree_precision() {
    let mold = row("Silicone", "service", 293.33);
    assert_eq!(
        pour_check(&row("Metal", "pour", 310.75), &mold),
        Err("Metal: pour 311 C is not below the rating of Silicone (293 C)".into())
    );
    let mut metal = row("Metal", "pour", 270.0);
    metal.values.insert(
        "melting".into(),
        row("unused", "melting", 300.75)
            .values
            .remove("melting")
            .expect("value"),
    );
    assert_eq!(
        pour_check(&metal, &mold),
        Err("Metal: melts up to 301 C, not below the rating of Silicone (293 C)".into())
    );
    assert_eq!(
        pour_check(&row("Metal", "other", 270.0), &mold),
        Err("Metal: no pour temperature from a source".into())
    );
    assert_eq!(
        pour_check(&metal, &row("Silicone", "other", 400.0)),
        Err("Silicone: no rated temperature from a source".into())
    );
}

#[test]
fn invalid_table_keeps_context_and_diagnostic_order() {
    let table = parse_table(
        "sample",
        r#"{
        "version": 1, "note": "", "default": "missing", "rows": {
            "sample": {"name": "Sample", "kind": "wrong", "values": {
                "range": {"min": 3, "max": 1, "checked": false}
            }, "rules": ["missing"]}
        }
    }"#,
    )
    .expect("synthetic table");
    let rules = mold::rules::rules().expect("rules");
    assert_eq!(
        check_table("sample", &table, &rules),
        [
            "sample: unknown default missing",
            "sample sample: unknown kind wrong",
            "sample sample.range: a number without a unit",
            "sample sample.range: min 3 above max 1",
            "sample sample.range: no source",
            "sample sample: unknown rule missing",
        ]
    );
}
