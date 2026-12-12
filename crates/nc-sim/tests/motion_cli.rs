//! `nc-sim <program> --format json` reports the path and the cycle time, the latter as
//! a finding in the shared form (CamCraftLabs#175, CamCraftLabs#34); and the machine
//! file refuses motion values without a source.

use std::path::PathBuf;
use std::process::Command;

use findings::{Finding, Severity};
use nc_sim::Machine;

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Runs the CLI on `program`, written to a file of its own (`name`: tests run in parallel).
fn json_of(name: &str, program: &str, machine: &str) -> serde_json::Value {
    let dir = std::env::temp_dir().join(format!("nc-sim-motion-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let file = dir.join(format!("{name}.nc"));
    std::fs::write(&file, program).expect("write program");
    let out = Command::new(env!("CARGO_BIN_EXE_nc-sim"))
        .arg(&file)
        .args(["--machine", machine, "--format", "json", "--facts"])
        .arg(here().join("../../data/ncfacts"))
        .output()
        .expect("run nc-sim");
    let _ = std::fs::remove_file(&file);
    serde_json::from_slice(&out.stdout).expect("json output")
}

const PROGRAM: &str =
    "G20 G17 G90 G94\nT1 M6\nS3000 M3\nG61\nG0 X1 Y1\nG1 Z-0.1 F30\nG2 X2 Y1 I0.5 J0\nM30\n";

#[test]
fn json_has_the_path_and_the_cycle_time_finding() {
    let machine = here().join("tests/data/motion-test-mill.toml");
    let v = json_of("test-mill", PROGRAM, machine.to_str().expect("utf-8 path"));
    assert_eq!(v["outcome"], "accepted");
    let path = v["path"].as_array().expect("path");
    assert_eq!(path.len(), 3);
    assert_eq!(path[2]["kind"], "arc");
    assert_eq!(path[1]["start"][0], 1.0);
    assert!(path.iter().all(|m| m["seconds"].as_f64().is_some()));
    let ct = &v["cycle_time"];
    let s = ct["seconds"].as_f64().expect("seconds");
    assert!(s > 7.0, "tool change 5 s and spindle 2 s at least: {s}");
    assert_eq!(ct["tool_changes"], 1);
    assert!(
        ct["parameters"]
            .as_array()
            .expect("parameters")
            .iter()
            .all(|p| p["basis"] == "calibration" || p["ncfact"].is_string()),
        "a value is either calibration or a cited fact: {ct}"
    );
    let findings = v["findings"]["findings"].as_array().expect("findings");
    let f: Finding = serde_json::from_value(
        findings
            .iter()
            .find(|f| f["rule_id"] == "NS-CYCLE-TIME")
            .expect("cycle-time finding")
            .clone(),
    )
    .expect("a finding");
    f.validate().expect("all fields of the form");
    assert_eq!(f.severity, Severity::Note);
    assert!(f.what.starts_with("estimated cycle time"), "{}", f.what);
}

#[test]
fn json_on_the_770mx_says_not_simulated_with_the_reason() {
    let machine = here().join("../../machines/tormach-770mx.toml");
    let v = json_of(
        "tormach-770mx",
        PROGRAM,
        machine.to_str().expect("utf-8 path"),
    );
    let ct = &v["cycle_time"];
    assert!(ct["seconds"].is_null());
    assert!(ct["lower_bound_seconds"].as_f64().is_some());
    let why = ct["not_simulated"].to_string();
    assert!(why.contains("motion.accel.x"), "{why}");
    let findings = v["findings"]["findings"].as_array().expect("findings");
    let f = findings
        .iter()
        .find(|f| f["rule_id"] == "NS-CYCLE-TIME")
        .expect("cycle-time finding");
    assert_eq!(f["what"], "cycle time not simulated");
}

fn with_motion(extra: &str) -> Result<Machine, String> {
    let base = std::fs::read_to_string(here().join("tests/data/motion-test-mill.toml"))
        .expect("test machine");
    let cut = base.find("[motion.").expect("motion section");
    Machine::from_toml(&format!("{}{extra}", &base[..cut]))
}

#[test]
fn machine_file_refuses_motion_values_without_a_source_or_page() {
    let no_source = "[motion.accel.x]\nvalue = 10.0\nbasis = \"calibration\"\nsource = \" \"\n";
    assert!(with_motion(no_source).is_err());
    let manual_no_page =
        "[motion.accel.x]\nvalue = 10.0\nbasis = \"manual\"\nsource = \"a manual\"\n";
    let e = with_motion(manual_no_page).expect_err("needs a page");
    assert!(e.contains("page"), "{e}");
    let e = with_motion(&format!("{manual_no_page}page = 0\n")).expect_err("no page 0");
    assert!(e.contains("needs its `page`"), "{e}");
    let zero = "[motion.rapid.x]\nvalue = 0.0\nbasis = \"calibration\"\nsource = \"x\"\n";
    assert!(with_motion(zero).is_err());
    let unknown_basis = "[motion.rapid.x]\nvalue = 1.0\nbasis = \"guess\"\nsource = \"x\"\n";
    assert!(with_motion(unknown_basis).is_err());
    let ok = "[motion.rapid.x]\nvalue = 1.0\nbasis = \"manual\"\nsource = \"a manual\"\npage = 3\n";
    assert!(with_motion(ok).is_ok());
}
