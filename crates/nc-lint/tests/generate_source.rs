//! A modal-group rule counts only the claims of the manual that it cites (CamCraftLabs#547).
//! Test data is our own: two made-up manuals, made-up codes.

use nc_lint::generate::{Spec, generate};

fn fact(subject: &str, group: &str, source: &str, page: u32) -> String {
    format!(
        "{{\"control\":\"t\",\"subject\":\"{subject}\",\"qualifier\":\"\",\"predicate\":\"in_modal_group\",\"object\":\"{group}\",\"source\":\"{source}\",\"pdf_page\":{page},\"extractor\":\"test\",\"trust\":\"page-checked\",\"extracted_at\":\"2026-12-14\"}}\n"
    )
}

const SPEC: &str = r#"
control = "t"
title = "t"
[docs]
"Manual A" = "A"
"Manual B" = "B"
[[rule]]
id = "T-01"
predicate = "in_modal_group"
groups = ["10"]
same_source = true
page = 5
clean = "G1\n"
fault = "G1 G2\n"
"#;

#[test]
fn group_rule_ignores_codes_of_another_manual() {
    let mut text = String::new();
    text += &fact("G01", "10", "Manual A", 5);
    text += &fact("G02", "10", "Manual A", 5);
    text += &fact("G03", "10", "Manual B", 900);
    let facts = ncfacts::parse_jsonl(&text, Some("t")).unwrap();
    let spec = Spec::from_toml(SPEC).unwrap();
    let out = generate(&spec, &facts).unwrap();
    assert!(out.contains("doc = \"A\""), "{out}");
    assert!(out.contains("[\"G01\", \"G02\"]"), "{out}");
    assert!(
        !out.contains("G03"),
        "a code of manual B is in a rule that cites manual A:\n{out}"
    );
    assert!(!out.contains("page = 900"), "{out}");
}
