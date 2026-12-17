//! `machinability analyze --format report` (CamCraftLabs#574): the shop report of a test part is
//! the sample checked in at tests/shop-report/<part>.md. A change of the report shows as a diff of
//! that file: write it again with SHOP_REPORT_WRITE=1 and read the diff before committing it.

use std::process::Command;

fn report(part: &str) -> String {
    let file = format!(
        "{}/../../data/machinability/parts/{part}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let o = Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &file, "--format", "report"])
        .output()
        .expect("run machinability");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).expect("utf-8")
}

fn sample(part: &str, got: &str) {
    let path = format!("{}/tests/shop-report/{part}.md", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("SHOP_REPORT_WRITE").is_some() {
        std::fs::write(&path, got).expect("write the sample");
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(got, want, "{path}");
}

#[test]
fn the_deep_hole_report_is_the_sample() {
    let got = report("deep_hole");
    assert!(
        got.starts_with("# Machinability report: deep_hole.brep.json\n"),
        "{got}"
    );
    assert!(got.contains("Score 90 of 100 (easy)"), "{got}");
    assert!(got.contains("| Coolant | Flood |"), "{got}");
    assert!(got.contains("`MACH-HOLE-DEEP`"), "{got}");
    assert!(got.contains("   - Faces: face 6\n"), "{got}");
    sample("deep_hole", &got);
}

#[test]
fn the_clean_part_report_is_the_sample() {
    sample("clean", &report("clean"));
}
