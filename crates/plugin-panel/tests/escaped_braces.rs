//! Provenance: our own catalog-check regressions for Rust formatting escape syntax (#711).
#[path = "code_text/mod.rs"]
#[allow(dead_code)]
mod code_text;

#[test]
fn escaped_braces_do_not_hide_visible_words() {
    for literal in [
        "{{Hidden words}}",
        "{{Outer {{Visible words}}}}",
        "{count} {{Hidden words}}",
        "{{{count}}} Visible words",
        "{{Title}}",
    ] {
        assert!(code_text::reads_as_text(literal), "missed {literal:?}");
    }
    for literal in ["{hidden words}", "{count:width$}", "{{key}}", "{value}"] {
        assert!(!code_text::reads_as_text(literal), "flagged {literal:?}");
    }
}
