//! The rules the moldability README must explain, read from the repository's files. Original design.

use super::read_root;

/// The name without its extension and the text of each file of a folder of the repository.
pub fn texts(folder: &str) -> Vec<(String, String)> {
    let dir = format!("{}/../../{folder}", env!("CARGO_MANIFEST_DIR"));
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new(); // no fragment waits
    };
    entries
        .map(|e| e.expect("entry").path())
        .map(|p| {
            let stem = p.file_stem().expect("name").to_string_lossy().into_owned();
            (stem, std::fs::read_to_string(&p).expect("text"))
        })
        .collect()
}

/// The rules the part checks can fire, from the mold crate's sources: the MOLD-* rules with
/// `part_check` in their file and the CAST-* part rules of `cast::PART_RULES`.
pub fn mold_part_rules() -> Vec<String> {
    let mut rules: Vec<String> = texts("data/mold/rules")
        .into_iter()
        .filter(|(_, text)| text.contains("\"part_check\": true"))
        .map(|(id, _)| id)
        .collect();
    let cast = read_root("crates/mold/src/cast.rs");
    let at = cast.find("pub const PART_RULES").expect("PART_RULES");
    let end = at + cast[at..].find("];").expect("end");
    rules.extend(
        cast[at..end]
            .split('"')
            .filter(|s| s.starts_with("CAST-"))
            .map(String::from),
    );
    assert!(rules.len() >= 20, "{rules:?}");
    rules
}
