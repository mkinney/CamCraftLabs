//! The tier rule is written twice (`support/supportlib.py` `tier_for` and `cmd_support.rs`).
//! This test runs the Python one on the same rows and demands the same tier, so that the
//! two cannot drift apart. CI has python3; elsewhere the test says it skipped.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::cmd_support::{Row, Support};

const TIERS: [&str; 7] = [
    "Pending", "Borked", "Bronze", "Silver", "Gold", "Platinum", "Native",
];

const SCRIPT: &str = r#"
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("supportlib", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
out = []
for rows in json.load(sys.stdin):
    out.append(m.tier_for(rows, "P", "drill")[0])
print(json.dumps(out))
"#;

/// Every pair of rows (tier, older) and every single row: 14 + 196 cases, plus none.
fn cases() -> Vec<Vec<(usize, bool)>> {
    let one: Vec<(usize, bool)> = (0..TIERS.len())
        .flat_map(|t| [(t, false), (t, true)])
        .collect();
    let mut all = vec![vec![]];
    all.extend(one.iter().map(|r| vec![*r]));
    for a in &one {
        for b in &one {
            all.push(vec![*a, *b]);
        }
    }
    all
}

#[test]
fn tier_rule_matches_the_python_rule() {
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../support/supportlib.py");
    let cases = cases();
    let json: Vec<Vec<serde_json::Value>> = cases
        .iter()
        .map(|rows| {
            rows.iter()
                .map(|(t, old)| {
                    serde_json::json!({ "post": "P", "feature": "drill", "tier": TIERS[*t], "older_post": old })
                })
                .collect()
        })
        .collect();
    let Ok(mut child) = Command::new("python3")
        .args(["-I", "-c", SCRIPT])
        .arg(&script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    else {
        assert!(
            std::env::var_os("CI").is_none(),
            "python3 is missing in CI: the tier drift test cannot run"
        );
        eprintln!("python3 not found: tier drift test skipped");
        return;
    };
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(serde_json::to_string(&json).expect("json").as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("python");
    assert!(out.status.success(), "python failed");
    let want: Vec<String> = serde_json::from_slice(&out.stdout).expect("python output");
    assert_eq!(want.len(), cases.len());
    for (rows, py) in cases.iter().zip(&want) {
        let s = Support {
            posts: vec![],
            rows: rows
                .iter()
                .map(|(t, old)| Row {
                    post: "P".into(),
                    feature: "drill".into(),
                    tier: TIERS[*t].into(),
                    older: *old,
                })
                .collect(),
            lint: vec![],
        };
        assert_eq!(s.tier("P", "drill").0, py, "rows {rows:?}");
    }
}
