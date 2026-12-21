//! Machine-limit citation validation: our own limits contract for CamCraftLabs#663.

use camcraft_postcheck::{Binding, Cite, Error, Limits, check};

#[test]
fn blank_sources_are_refused_by_every_input_path() {
    let binding = Binding::builtin("linuxcnc").expect("binding");
    for source in ["", " ", "\t\r\n", "\u{2003}\u{a0}"] {
        let text = serde_json::json!({
            "units": "mm", "source": source, "x": [0, 0]
        })
        .to_string();
        let error = Limits::from_json(&text).expect_err("blank source");
        assert!(matches!(error, Error::Limits(_)));
        assert!(error.to_string().contains("source"));
        // Deserializing directly bypasses from_json, but check must still refuse it.
        let mut limits: Limits = serde_json::from_str(&text).expect("JSON");
        for numeric_limits in [true, false] {
            if !numeric_limits {
                limits.x = None;
            }
            assert!(limits.validate().is_err());
            let error = check("", &binding, Some(&limits)).expect_err("blank source");
            assert!(matches!(error, Error::Limits(_)));
            assert!(error.to_string().contains("source"));
        }
    }
}

#[test]
fn supplied_source_is_preserved_in_limit_findings() {
    let binding = Binding::builtin("linuxcnc").expect("binding");
    let source = "  Synthetic fixture — revision 2, table 3  ";
    let limits = Limits::from_json(
        &serde_json::json!({
            "units": "mm", "source": source, "x": [0, 0],
            "spindle_max": 0, "feed_max": 0
        })
        .to_string(),
    )
    .expect("valid source");
    let report = check(
        "G21 G17 G90 G54 G94 G97\nS1 M3\nG0 X0 Y0 Z0\nG1 X1 F1\n",
        &binding,
        Some(&limits),
    )
    .expect("check");
    for id in ["soft-limit", "spindle-max", "feed-max"] {
        let finding = report.findings.iter().find(|f| f.check == id).expect(id);
        assert_eq!(
            finding.cite,
            Cite::Limits {
                source: source.into()
            }
        );
    }
}
