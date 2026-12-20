//! Tests of the plain summary (CamCraftLabs#261, #337).

use super::*;
use crate::rules::rules;

#[test]
fn no_findings_names_the_setups_and_the_checks() {
    let s = summary(
        0,
        "no findings",
        &["top".into()],
        &["a".into(), "b c".into()],
    );
    assert_eq!(
        s,
        "No problems found: all faces reachable in 1 setup (top). Checked: a, b c. Not checked: see the notes below."
    );
    let two = summary(0, "", &["top".into(), "bottom".into()], &["a".into()]);
    assert!(two.starts_with("No problems found: all faces reachable in 2 setups (top, bottom)."));
    assert!(
        summary(0, "", &[], &["a".into()]).starts_with("No problems found: no face needs a tool.")
    );
    // With findings, the problems and their places lead (CamCraftLabs#263).
    assert!(
        summary(3, "1 problem in 3 places", &["top".into()], &["a".into()])
            .starts_with("1 problem in 3 places. Checked: a.")
    );
}

#[test]
fn the_clean_headline_is_one_line_and_the_label_counts_the_checks() {
    assert_eq!(no_problems(), "No problems found.");
    assert_eq!(checks_label(17), "What was checked (17 checks)");
    assert_eq!(checks_label(1), "What was checked (1 check)");
}

#[test]
fn the_checks_come_from_the_rules_table() {
    let r = rules().expect("rules");
    let s = Settings::default();
    let c = checks(&r, &s);
    // these need a setting; no count, so that a new rule changes nothing here
    for id in [
        "MACH-STOCK",
        "MACH-TRAVEL",
        "MACH-NEAR-TRAVEL",
        "MACH-THREAD",
        "MACH-THREAD-ENGAGE",
        "MACH-FINISH",
        "MACH-SPINDLE-SPEED",
        "MACH-SHEET-BEND",
        "MACH-HARDEN",
    ] {
        assert!(!c.contains(&r.rules[id].title.to_lowercase()), "{id}");
    }
    let fine = Settings {
        finish_ra: 0.8,
        ..Settings::default()
    };
    assert_eq!(checks(&r, &fine).len(), c.len() + 1);
    assert!(c.contains(&"sharp inside corner".to_string()));
    assert!(!c.contains(&"part is larger than the stock".to_string()));
    let with_stock = Settings {
        stock: Some([10.0, 10.0, 10.0]),
        ..Settings::default()
    };
    assert!(checks(&r, &with_stock).contains(&"part is larger than the stock".to_string()));
}
