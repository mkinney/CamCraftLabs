//! The hygiene scripts (CamCraftLabs#56) write the shared findings form. This
//! test reads the golden report that their seeded cases make and checks that
//! the crate accepts it and that every finding is complete. Original work.

use findings::Report;

const GOLDEN: &str = include_str!("../../../hygiene/tests/golden/findings.json");

#[test]
fn hygiene_golden_report_is_valid_in_the_shared_form() -> Result<(), String> {
    let report = Report::from_json(GOLDEN)?;
    assert!(report.findings.len() >= 8, "golden report is too small");
    for f in &report.findings {
        f.validate()?;
        assert!(f.tool.starts_with("hygiene-"), "{}: tool name", f.rule_id);
    }
    Ok(())
}
