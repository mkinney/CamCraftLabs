//! Merge of two small hand-written fact sets (our own example facts, tests/merge/{a,b}).

use ncfacts::{FactSet, merge};
use std::path::Path;

fn sets() -> (FactSet, FactSet) {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/merge");
    (
        FactSet::load_dir(&d.join("a")).unwrap(),
        FactSet::load_dir(&d.join("b")).unwrap(),
    )
}

#[test]
fn matched_added_and_disagreements() {
    let (a, b) = sets();
    let r = merge(&a, &b, 10).unwrap();
    assert_eq!((a.len(), b.len()), (3, 4));
    // G43 in_modal_group 8 from "Demo manual" p3 is in both.
    assert_eq!(r.matched_claims, 1);
    assert_eq!(r.matched_keys, 1);
    // G90 is a new key; G43 gains a second source.
    assert_eq!(r.added_from_b, 1);
    assert_eq!(r.extra_sources, 1);
    // G54 only in A.
    assert_eq!(r.only_in_a, 1);
    // G49 cancels: A says G43, B says G44.
    assert_eq!(r.disagreements.len(), 1);
    let d = &r.disagreements[0];
    assert_eq!(d.key.1, "G49");
    assert_eq!(
        (d.only_a.as_slice(), d.only_b.as_slice()),
        (&["G43".to_string()][..], &["G44".to_string()][..])
    );
    assert!(d.shared.is_empty());
}

#[test]
fn merge_keeps_every_claim() {
    let (a, b) = sets();
    let r = merge(&a, &b, 10).unwrap();
    // 3 + 4 claims, one identical: 6. Nothing is overwritten.
    assert_eq!(r.merged.len(), 6);
    let objs: Vec<&str> = r
        .merged
        .iter()
        .filter(|f| f.subject == "G49")
        .map(|f| f.object.as_str())
        .collect();
    assert_eq!(objs, ["G43", "G44"]);
}

#[test]
fn merge_is_symmetric_in_what_it_keeps() {
    let (a, b) = sets();
    let ab = merge(&a, &b, 10).unwrap();
    let ba = merge(&b, &a, 10).unwrap();
    assert_eq!(ab.merged.len(), ba.merged.len());
    assert_eq!(ab.disagreements.len(), ba.disagreements.len());
    assert_eq!(ab.matched_claims, ba.matched_claims);
}

#[test]
fn merge_with_itself_adds_nothing() {
    let (a, _) = sets();
    let r = merge(&a, &a, 10).unwrap();
    assert_eq!(r.merged.len(), a.len());
    assert_eq!(r.matched_claims, a.len());
    assert!(r.disagreements.is_empty());
    assert_eq!(r.added_from_b + r.extra_sources + r.only_in_a, 0);
}

#[test]
fn coverage_flags_thin_controls() {
    let (a, b) = sets();
    let r = merge(&a, &b, 10).unwrap();
    assert_eq!(r.coverage.len(), 1);
    let c = &r.coverage[0];
    assert_eq!(
        (c.control.as_str(), c.claims, c.subjects, c.predicates),
        ("demo", 6, 4, 2)
    );
    assert!(c.thin);
    assert!(!merge(&a, &b, 5).unwrap().coverage[0].thin);
}

#[test]
fn cli_prints_the_report_and_writes_the_merge() {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/merge");
    let out = std::env::temp_dir().join(format!("ncfacts-merge-{}", std::process::id()));
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_ncfacts"))
        .arg("merge")
        .arg(d.join("a"))
        .arg(d.join("b"))
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(o.status.success());
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.contains("disagreements: 1"), "{text}");
    assert!(text.contains("demo: 6 claims"), "{text}");
    // The written merge loads again as a valid set.
    assert_eq!(FactSet::load_dir(&out).unwrap().len(), 6);
    std::fs::remove_dir_all(&out).unwrap();
    let bad = std::process::Command::new(env!("CARGO_BIN_EXE_ncfacts"))
        .arg("merge")
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
}
