//! Browser G72 findings from stored Haas 96-8210 p. 402 facts; own test programs.
use postcheck_web::report::check_json;
use serde_json::Value;

#[test]
fn collected_bolt_line_rules_reach_the_browser() {
    let report: Value =
        serde_json::from_str(&check_json("haas-ngc-mill", "", "G72 I10\nG72 I10 L6\n"))
            .expect("report JSON");
    let findings = report["findings"].as_array().expect("findings");
    assert_eq!(findings.len(), 1, "{report}");
    let hit = &findings[0];
    assert_eq!(hit["line"], 1);
    assert_eq!(hit["block"], "G72 I10");
    assert_eq!(hit["severity"], "warning");
    assert_eq!(hit["check"], "word-needed");
    assert_eq!(hit["cite"]["page"], 402);
    assert!(
        hit["cite"]["source"]
            .as_str()
            .expect("source")
            .contains("96-8210")
    );
    assert!(report["skipped_total"].as_u64().expect("skipped") >= 2);
}
