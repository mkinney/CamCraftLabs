//! The `mold` command: formats, the draft script file, and errors (exit 2).

mod common;

use common::data;
use serde_json::Value;
use std::process::Command;

fn mold(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(args)
        .output()
        .expect("run mold");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn part(name: &str) -> String {
    data(&format!("parts/{name}.brep.json"))
}

#[test]
fn check_prints_text_json_and_markdown() {
    let p = part("undercut");
    let (code, out, _) = mold(&["check", &p]);
    assert_eq!(code, 0);
    assert!(
        out.contains("pull +Z") && out.contains("MOLD-UNDERCUT"),
        "{out}"
    );
    let (code, out, _) = mold(&["check", &p, "--format", "json", "--material", "ABS"]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["material"], "abs");
    let (code, out, _) = mold(&["check", &p, "--format", "markdown"]);
    assert_eq!(code, 0);
    assert!(out.contains("MOLD-UNDERCUT"), "{out}");
}

#[test]
fn draft_script_writes_the_solid_draft_steps() {
    let file = std::env::temp_dir().join(format!("mold-draft-{}.json", std::process::id()));
    let f = file.to_str().expect("path");
    let (code, _, err) = mold(&["check", &part("draft"), "--draft-script", f]);
    assert_eq!(code, 0, "{err}");
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("script")).expect("json");
    let _ = std::fs::remove_file(&file);
    let steps = v["commands"].as_array().expect("commands");
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|s| s["command"] == "solid.draft"));
    // no draft finding, no script
    let (code, _, err) = mold(&["check", &part("clean"), "--draft-script", f]);
    assert_eq!(code, 2);
    assert!(err.contains("no draft finding"), "{err}");
}

#[test]
fn bad_arguments_exit_2() {
    for args in [
        vec!["check"],
        vec!["check", "x.step", "--pull", "sideways"],
        vec!["check", "x.step", "--parting", "low"],
        vec!["check", "x.step", "--material", "wood"],
        vec!["check", "x.step", "--texture", "0"],
        vec!["check", "x.step", "--nope"],
        vec!["check", "/no/such/part.step"],
        vec!["frobnicate"],
    ] {
        let (code, _, err) = mold(&args);
        assert_eq!(code, 2, "{args:?}");
        assert!(err.starts_with("mold: "), "{err}");
    }
    let (code, _, err) = mold(&["check", &part("clean"), "--format", "xml"]);
    assert_eq!((code, err.contains("unknown format")), (2, true));
}
