// The refs command line: BibTeX, RIS and CSL-JSON in, JSONL out, BibTeX and CSL-JSON out again,
// a merge with a disagreement, a folder of PDFs in, and an audit of a refs file.
// CamCraftLabs#20, CamCraftLabs#94.
mod support;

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

#[test]
fn ris_and_csl_through_the_command_line() {
    let ris = scratch("formats.ris");
    std::fs::write(
        &ris,
        "TY  - JOUR\n\
         AU  - Example, C.\n\
         T1  - A Command Line Note\n\
         PY  - 2024\n\
         DO  - 10.1234/cli\n\
         PB  - Example Press\n\
         ER  - \n",
    )
    .expect("write RIS");
    let imported = refs(&["import-ris", ris.to_str().expect("path")]);
    assert!(
        imported.status.success(),
        "{:?}",
        String::from_utf8_lossy(&imported.stderr)
    );
    let jsonl = String::from_utf8(imported.stdout).expect("utf-8");
    assert_eq!(jsonl.lines().count(), 1);

    let records = scratch("formats.jsonl");
    std::fs::write(&records, &jsonl).expect("write records");
    let csl = refs(&["export-csl", records.to_str().expect("path")]);
    assert!(
        csl.status.success(),
        "{:?}",
        String::from_utf8_lossy(&csl.stderr)
    );
    let csl_text = String::from_utf8(csl.stdout).expect("utf-8");
    assert!(
        csl_text.contains("\"type\": \"article-journal\""),
        "{csl_text}"
    );

    let csl_file = scratch("formats.csl.json");
    std::fs::write(&csl_file, csl_text).expect("write CSL-JSON");
    let again = refs(&["import-csl", csl_file.to_str().expect("path")]);
    assert!(
        again.status.success(),
        "{:?}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(String::from_utf8(again.stdout).expect("utf-8"), jsonl);
}

/// A small preprint fixture: the arXiv id on the page makes the publisher "arXiv" by itself.
fn cli_preprint() -> Vec<u8> {
    support::make_pdf(&support::Spec {
        pages: vec![vec![
            "arXiv:2401.00001v2 [cs.CG] 3 Jan 2024",
            "Cli Toolpath Study of Deep Pockets",
        ]],
        info: vec![
            ("Author", "Example, C."),
            ("CreationDate", "D:20240315120000Z"),
        ],
        xmp: None,
        compress: false,
        raw_flate: None,
    })
}

#[test]
fn import_pdf_through_the_command_line() {
    let dir = scratch("cli-pdfs");
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::write(dir.join("paper.pdf"), cli_preprint()).expect("write paper");
    std::fs::write(dir.join("broken.pdf"), b"this is not a PDF at all").expect("write broken");
    std::fs::write(dir.join("notes.txt"), b"not a PDF, not even named like one")
        .expect("write notes");

    let out = refs(&["import-pdf", dir.to_str().expect("path")]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "one file is skipped, so the exit code is 1"
    );
    let jsonl = String::from_utf8(out.stdout).expect("utf-8");
    assert_eq!(jsonl.lines().count(), 1, "the good PDF becomes one record");
    assert!(jsonl.contains("\"arxiv\":\"2401.00001\""), "{jsonl}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("skipped broken.pdf"), "{err}");
    assert!(err.contains("not a readable PDF"), "{err}");
    assert!(
        !err.contains("notes.txt"),
        "a non-PDF file is ignored, not skipped: {err}"
    );

    // With only the good file in the folder, the command exits 0.
    let good = scratch("cli-pdfs-good");
    std::fs::create_dir_all(&good).expect("mkdir");
    std::fs::write(good.join("paper.pdf"), cli_preprint()).expect("write paper");
    let out = refs(&["import-pdf", good.to_str().expect("path")]);
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout)
            .expect("utf-8")
            .lines()
            .count(),
        1
    );
}

#[test]
fn audit_through_the_command_line() {
    let clean_rec = r#"{"id": "audittest2020note", "authors": ["Tester, T."], "title": "A note", "year": 2020, "type": "article", "doi": "10.1234/abc", "publisher": "Example Press", "url": "https://doi.org/10.1234/abc", "topics": [], "used_by": []}"#;

    let good = scratch("cli-audit-good.jsonl");
    std::fs::write(&good, format!("{clean_rec}\n")).expect("write good");
    let out = refs(&["audit", good.to_str().expect("path")]);
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("1 records, 0 findings"), "{err}");

    let bad_rec = clean_rec
        .replace("audittest2020note", "audittest2021note")
        .replace("A note", "Notes with renishaw in them");
    let bad = scratch("cli-audit-bad.jsonl");
    std::fs::write(&bad, format!("{clean_rec}\n{bad_rec}\n")).expect("write bad");
    let out = refs(&["audit", bad.to_str().expect("path")]);
    assert_eq!(out.status.code(), Some(1), "a finding exits 1");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("cli-audit-bad.jsonl: line 2: cleanroom"),
        "{err}"
    );
    assert!(err.contains("2 records, 1 findings"), "{err}");
}
