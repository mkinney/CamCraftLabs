//! Haas G70 word presence, from stored page-checked 96-8210 p. 401 facts; own test programs.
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
            assert!(citation.contains("401"), "{citation}");
            assert!(citation.contains("96-8210"), "{citation}");
            f.message
        })
        .collect()
}

#[test]
fn bolt_circle_needs_radius_and_count_in_its_block() {
    for text in ["G70", "g070 (I10 L6)", "I10 L6\nG70"] {
        assert_eq!(
            words("haas-ngc-mill", text),
            ["G70 with no I word", "G70 with no L word"]
        );
    }
    assert_eq!(words("haas-ngc-mill", "G70 I10"), ["G70 with no L word"]);
    assert_eq!(words("haas-ngc-mill", "G70 L6"), ["G70 with no I word"]);
}

#[test]
fn presence_does_not_validate_values_or_other_controls() {
    for text in ["G70 I10 L6", "g070i0l0", "G70 I-1 L0.5", "G0 X1"] {
        assert!(words("haas-ngc-mill", text).is_empty(), "{text}");
    }
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(words(control, "G70").is_empty(), "{control}");
    }
}

#[test]
fn expression_blocks_remain_unevaluated() {
    let binding = Binding::builtin("haas-ngc-mill").expect("binding");
    let report = check("G70 I#1", &binding, None).expect("report");
    assert!(!report.skipped.is_empty());
    assert!(words("haas-ngc-mill", "G70 I#1").is_empty());
}
