//! The example fact of docs/ncfacts-contributing.md must load: the guide shows
//! a machine-confirmed fact the loader accepts (CamCraftLabs#2, scope 5).

use std::path::PathBuf;

use ncfacts::{Trust, parse_jsonl};

fn guide() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ncfacts-contributing.md");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The first fenced ```json block of the guide, with its closing newline.
fn first_json_block(text: &str) -> String {
    let rest = text
        .split_once("```json\n")
        .map(|(_, r)| r)
        .unwrap_or_else(|| panic!("the guide has no ```json block"));
    let block = rest
        .split_once("\n```")
        .map(|(b, _)| b)
        .unwrap_or_else(|| panic!("the guide's ```json block is not closed"));
    format!("{block}\n")
}

#[test]
fn the_guide_example_loads_as_machine_confirmed() {
    let line = first_json_block(&guide());
    let facts = parse_jsonl(&line, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].trust, Trust::MachineConfirmed);
    assert!(facts[0].trust.is_verified());
}
