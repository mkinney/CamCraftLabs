//! Haas G71 word presence, from stored page-checked 96-8210 p. 402 facts; own test programs.
use camcraft_postcheck::{Binding, Category, Severity, check};

fn words(control: &str, text: &str) -> Vec<String> {
    let binding = Binding::builtin(control).expect("binding");
    check(text, &binding, None)
        .expect("report")
        .findings
        .into_iter()
        .filter(|f| f.category == Category::Words)
        .map(|f| {
            assert_eq!(f.severity, Severity::Warning);
            let citation = f.cite.to_string();
            assert!(citation.contains("402"), "{citation}");
            assert!(citation.contains("96-8210"), "{citation}");
            f.message
        })
        .collect()
}

#[test]
fn bolt_arc_needs_radius_spacing_and_count_in_its_block() {
    for text in ["G71", "g071 (I10 K15 L6)", "I10 K15 L6\nG71"] {
        assert_eq!(
            words("haas-ngc-mill", text),
            [
                "G71 with no I word",
                "G71 with no K word",
                "G71 with no L word"
            ]
        );
    }
    assert_eq!(
        words("haas-ngc-mill", "G71 I10 K15"),
        ["G71 with no L word"]
    );
    assert_eq!(words("haas-ngc-mill", "G71 K15 L6"), ["G71 with no I word"]);
}

#[test]
fn presence_does_not_validate_values_or_other_controls() {
    for text in ["G71 I10 K15 L6", "g071i0k0l0", "G71 I-1 K-15 L0.5", "G0 X1"] {
        assert!(words("haas-ngc-mill", text).is_empty(), "{text}");
    }
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(words(control, "G71").is_empty(), "{control}");
    }
}

#[test]
fn expression_blocks_remain_unevaluated() {
    let binding = Binding::builtin("haas-ngc-mill").expect("binding");
    let report = check("G71 I#1", &binding, None).expect("report");
    assert!(!report.skipped.is_empty());
    assert!(words("haas-ngc-mill", "G71 I#1").is_empty());
}

#[test]
fn spacing_is_required_and_semicolon_starts_a_new_block() {
    assert_eq!(words("haas-ngc-mill", "G71 I10 L6"), ["G71 with no K word"]);
    assert_eq!(
        words("haas-ngc-mill", "G71 I10 L6; K15"),
        ["G71 with no K word"]
    );
    assert!(words("haas-ngc-mill", "G71 I10 K15 L6; G0 X0").is_empty());
}
