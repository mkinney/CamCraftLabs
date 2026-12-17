//! `mold check --format report` (CamCraftLabs#574): the shop report of a test part is the sample
//! checked in at tests/shop-report/<part>.md. A change of the report shows as a diff of that file:
//! write it again with SHOP_REPORT_WRITE=1 and read the diff before committing it.

mod common;

use common::data;
use std::process::Command;

fn report(part: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
        .args([
            "check",
            &data(&format!("parts/{part}.brep.json")),
            "--format",
            "report",
        ])
        .output()
        .expect("run mold");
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
fn the_undercut_box_report_is_the_sample() {
    let got = report("undercut");
    // What a shop needs: the part without its folder, the settings, the rating, and each finding
    // with its faces and a fix in words (the draft step's JSON is for scripts, not for a shop).
    assert!(
        got.starts_with("# Moldability report: undercut.brep.json\n"),
        "{got}"
    );
    assert!(got.contains("| Pull | +Z |"), "{got}");
    assert!(got.contains("`MOLD-UNDERCUT`"), "{got}");
    assert!(
        got.contains("   - Faces: face 11, face 12, face 13, face 14\n"),
        "{got}"
    );
    assert!(
        !got.contains("solid.draft") && !got.contains("SolidCraft step"),
        "{got}"
    );
    sample("undercut", &got);
}

#[test]
fn the_clean_part_report_is_the_sample() {
    sample("clean", &report("clean"));
}
