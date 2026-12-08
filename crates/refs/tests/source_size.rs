// The AGENTS.md rule that files stay under 400 lines, pinned over this crate's sources;
// the review of PR 113 found the rule untested, so a scan pins it (CamCraftLabs#20).
use std::{fs, path::Path};

#[test]
fn every_source_file_stays_under_400_lines() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut over: Vec<String> = Vec::new();
    for entry in fs::read_dir(&src).expect("the crate has a src folder") {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("a source file reads as text");
        let lines = text.lines().count();
        if lines >= 400 {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            over.push(format!("{name}: {lines} lines"));
        }
    }
    assert!(
        over.is_empty(),
        "AGENTS.md: files stay under 400 lines, but these are over: {over:?}"
    );
}
