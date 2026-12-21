//! Haas G72 presence from stored page-checked 96-8210 Rev V p. 402 facts; own test programs.
use camcraft_postcheck::{Binding, Category, Severity, check};

fn words(control: &str, text: &str) -> Vec<String> {
    let binding = Binding::builtin(control).expect("binding");
    check(text, &binding, None)
        .expect("report")
        .findings
        .into_iter()
        .filter(|f| f.category == Category::Words && f.message.starts_with("G72 "))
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
fn bolt_line_needs_spacing_and_count_in_its_block() {
    for text in ["G72", "g072 (I10 L6)", "I10 L6\nG72", "G72;I10 L6"] {
        assert_eq!(
            words("haas-ngc-mill", text),
            ["G72 with no I word", "G72 with no L word"],
            "{text}"
        );
    }
    assert_eq!(words("haas-ngc-mill", "G72 I10"), ["G72 with no L word"]);
    assert_eq!(words("haas-ngc-mill", "G72 L6"), ["G72 with no I word"]);
}

#[test]
fn presence_does_not_validate_values_or_other_codes_or_controls() {
    for text in [
        "G72 I10 L6",
        "g072i0l0",
        "G72 I-1 L0.5",
        "G720",
        "G72.1",
        "G71.99",
        "G72.01",
    ] {
        assert!(words("haas-ngc-mill", text).is_empty(), "{text}");
    }
    // The same code written with a decimal point is still G72.
    assert_eq!(words("haas-ngc-mill", "G72.0 I10"), ["G72 with no L word"]);
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(words(control, "G72").is_empty(), "{control}");
    }
}

#[test]
fn expressions_remain_unevaluated_and_motion_remains_unfollowed() {
    let binding = Binding::builtin("haas-ngc-mill").expect("binding");
    for text in ["G72 I#1", "G72 L[2+3]"] {
        let report = check(text, &binding, None).expect("report");
        assert!(!report.skipped.is_empty());
        assert!(words("haas-ngc-mill", text).is_empty());
    }
    let report = check("G72 I10 L6", &binding, None).expect("report");
    assert!(!report.skipped.is_empty(), "G72 is not simulated");
}
