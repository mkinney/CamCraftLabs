// The refs command line: BibTeX in, JSONL out, BibTeX out again, and a merge with a disagreement.
use std::path::PathBuf;
use std::process::{Command, Output};

fn refs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_refs"))
        .args(args)
        .output()
        .expect("refs runs")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    dir.join(name)
}

#[test]
fn import_export_merge_through_the_command_line() {
    let bib = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/sample.bib");
    let imported = refs(&["import-bib", bib]);
    assert_eq!(
        imported.status.code(),
        Some(1),
        "one entry is skipped, so the exit code is 1"
    );
    assert!(String::from_utf8_lossy(&imported.stderr).contains("skipped nodoi2000"));
    let jsonl = String::from_utf8(imported.stdout).expect("utf-8");
    assert_eq!(jsonl.lines().count(), 2);

    let a = scratch("cli-a.jsonl");
    std::fs::write(&a, &jsonl).expect("write a");
    let exported = refs(&["export-bib", a.to_str().expect("path")]);
    assert!(exported.status.success());
    let text = String::from_utf8(exported.stdout).expect("utf-8");
    assert!(text.contains("@article{bahloul2024automatic,"), "{text}");
    assert!(text.contains("archiveprefix = {arXiv}"), "{text}");

    let same = refs(&[
        "merge",
        a.to_str().expect("path"),
        a.to_str().expect("path"),
    ]);
    assert!(same.status.success());
    assert_eq!(String::from_utf8_lossy(&same.stdout).lines().count(), 2);

    let b = scratch("cli-b.jsonl");
    std::fs::write(&b, jsonl.replace("\"year\":2024", "\"year\":2023")).expect("write b");
    let differ = refs(&[
        "merge",
        a.to_str().expect("path"),
        b.to_str().expect("path"),
    ]);
    assert_eq!(differ.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&differ.stderr).contains("DISAGREE doi:10.48084/etasr.7669 year")
    );
    assert_eq!(
        String::from_utf8_lossy(&differ.stdout).lines().count(),
        3,
        "both claims are kept"
    );
}

#[test]
fn usage_error_exits_2() {
    assert_eq!(refs(&["nonsense"]).status.code(), Some(2));
}
