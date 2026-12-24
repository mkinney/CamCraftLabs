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
#[cfg_attr(windows, ignore = "needs python3: the bot runs on Linux only")]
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
                    machine: "M".into(),
                    feature: "drill".into(),
                    tier: TIERS[*t].into(),
                    materials: vec![],
                    older: *old,
                })
                .collect(),
            lint: vec![],
        };
        assert_eq!(s.tier("P", "drill").0, py, "rows {rows:?}");
    }
}

/// The four-number grade and the report link are written twice (`support/reportlib.py`
/// and `cmd_report.rs`); this test runs the Python one over a grid of measured values in
/// both units and demands the same answer: the unit, the tier, every formatted number,
/// the ids out of band, and every query parameter of the link. CI has python3; elsewhere
/// the test says it skipped.
const REPORT_SCRIPT: &str = r#"
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("reportlib", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
loaded = m.load(sys.argv[2])
out = []
for case in json.load(sys.stdin):
    try:
        g = m.grade_all(loaded, case["values"], case.get("units"))
    except m.ReportError:
        out.append(None)
        continue
    post, p = m.find_post(loaded, "Tormach PathPilot")
    machine = m.find_machine(loaded, "Tormach 770MX")
    notes = m.notes_text(loaded, post, machine["model"], g, case.get("notes", ""))
    params = m.link_params(loaded, post, p, machine, "drift", g, notes)
    out.append({"units": g["units"], "tier": g["tier"],
                "results": [[r["label"], m._num(r["value"]), m._fixed3(r["nominal"]),
                             m._fixed3(r["band"]), m._num(r["deviation"]), r["in_band"]]
                            for r in g["results"]],
                "out": [r["id"] for r in g["out"]],
                "params": [[k, v] for k, v in params]})
print(json.dumps(out))
"#;

/// One case: four measured values, the unit option (when given) and the reporter's notes.
struct Case {
    values: [f64; 4],
    units: Option<&'static str>,
    notes: &'static str,
}

fn report_cases() -> Vec<Case> {
    let nominal = [1.250_f64, 0.750, 0.375, 0.100];
    let nominal_mm = [31.750_f64, 19.050, 9.525, 2.540];
    let real = [1.251_f64, 0.757, 0.371, 0.099];
    let mut cases = vec![
        Case {
            values: nominal,
            units: None,
            notes: "",
        },
        Case {
            values: nominal_mm,
            units: None,
            notes: "",
        },
        Case {
            values: real,
            units: None,
            notes: "",
        },
        Case {
            values: real,
            units: None,
            notes: "calipers, two  measurers",
        },
        Case {
            values: nominal,
            units: Some("mm"),
            notes: "",
        },
        Case {
            values: nominal_mm,
            units: Some("inch"),
            notes: "",
        },
        Case {
            values: [1.250, 19.050, 0.375, 0.100],
            units: None,
            notes: "",
        }, // mixed: refused
        Case {
            values: [31.750, 0.750, 9.525, 2.540],
            units: None,
            notes: "",
        }, // mixed: refused
    ];
    // Every measurement, out of band on each side, in both units: the band edge, half the
    // band, just past the band, and the nominal again.
    let bands_inch = [0.005_f64, 0.005, 0.005, 0.005];
    let bands_mm = [0.127_f64, 0.127, 0.127, 0.127];
    for unit in [0, 1] {
        let (base, bands) = if unit == 0 {
            (nominal, bands_inch)
        } else {
            (nominal_mm, bands_mm)
        };
        for (i, band) in bands.iter().enumerate() {
            for factor in [0.0_f64, 0.5, 1.0, 1.0001, -1.0, -0.5, -1.0001] {
                let mut values = base;
                values[i] = base[i] + factor * band;
                cases.push(Case {
                    values,
                    units: None,
                    notes: "",
                });
            }
        }
    }
    cases
}

#[test]
#[cfg_attr(windows, ignore = "needs python3: the bot runs on Linux only")]
fn report_grade_and_link_match_the_python_module() {
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../support/reportlib.py");
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/support");
    let cases = report_cases();
    let input: Vec<serde_json::Value> = cases
        .iter()
        .map(|c| serde_json::json!({ "values": c.values, "units": c.units, "notes": c.notes }))
        .collect();
    let Ok(mut child) = Command::new("python3")
        .args(["-I", "-c", REPORT_SCRIPT])
        .arg(&script)
        .arg(&data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    else {
        assert!(
            std::env::var_os("CI").is_none(),
            "python3 is missing in CI: the report drift test cannot run"
        );
        eprintln!("python3 not found: report drift test skipped");
        return;
    };
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(serde_json::to_string(&input).expect("json").as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("python");
    assert!(
        out.status.success(),
        "python failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let want: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).expect("python output");
    assert_eq!(want.len(), cases.len());

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = crate::cmd_report::Report::load(&root).expect("report data loads");
    let machine = report
        .find_machine("Tormach 770MX")
        .expect("machine on the list");
    let (post_name, sha) = report.find_post("Tormach PathPilot").expect("post shipped");
    for (case, py) in cases.iter().zip(&want) {
        let units = report.units(&case.values, case.units);
        let Ok(units) = units else {
            assert!(
                py.is_null(),
                "case {:?}: Python graded but Rust refused",
                case.values
            );
            continue;
        };
        assert!(
            !py.is_null(),
            "case {:?}: Rust graded but Python refused",
            case.values
        );
        let g = report.grade(&case.values, &units);
        let notes = report.notes_text(post_name, &machine.model, &g, case.notes);
        let params = report.link_params(machine, post_name, sha, &g, "drift", &notes);
        let got = serde_json::json!({
            "units": g.units, "tier": g.tier,
            "results": g.results.iter().map(|r| serde_json::json!([
                r.label, crate::cmd_report::num(r.value), crate::cmd_report::fixed3(r.nominal),
                crate::cmd_report::fixed3(r.band), crate::cmd_report::num(r.deviation), r.in_band])).collect::<Vec<_>>(),
            "out": g.out,
            "params": params.iter().map(|(k, v)| serde_json::json!([k, v])).collect::<Vec<_>>(),
        });
        assert_eq!(
            &got, py,
            "case {:?} units {:?} notes {:?}",
            case.values, case.units, case.notes
        );
    }
}
