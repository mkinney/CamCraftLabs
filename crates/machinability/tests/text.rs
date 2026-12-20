//! The catalog of the finding texts (CamCraftLabs#711): a file whose texts are in the catalog has
//! none in its code, every id in the code has a text, and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;

use code_text::{literals, reads_as_text, sources};
use machinability::text::{CATALOGS, language, tf};
use std::collections::BTreeSet;
use std::path::Path;

/// The files whose texts are still in the code. Take a file out when its texts move to the
/// catalog; a new file writes its texts there from the start.
const NOT_YET: [&str; 38] = [
    "analysis.rs",
    "apply.rs",
    "brep.rs",
    "card.rs",
    "cbore_table.rs",
    "chamferfix.rs",
    "closeup.rs",
    "fix.rs",
    "freeform.rs",
    "freeform_text.rs",
    "groups.rs",
    "hold.rs",
    "holefix.rs",
    "holefix_check.rs",
    "holefix_plan.rs",
    "machines.rs",
    "main.rs",
    "material.rs",
    "material_list.rs",
    "mcp.rs",
    "mcp_fix.rs",
    "near.rs",
    "page.rs",
    "plan.rs",
    "reader.rs",
    "render.rs",
    "rules.rs",
    "settings.rs",
    "sheet.rs",
    "sheet_bend.rs",
    "sheet_corners.rs",
    "sheet_holes.rs",
    "slotfix.rs",
    "specs.rs",
    "stock.rs",
    "summary.rs",
    "table.rs",
    "textout.rs",
];

/// Every literal of the crate's code as (file, line, literal), without its unit tests.
fn code() -> Vec<(String, usize, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for path in sources(&src) {
        let name = path.strip_prefix(&src).expect("in src");
        let name = name.to_string_lossy().replace('\\', "/");
        if name.ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source");
        for (line, literal) in literals(&text) {
            out.push((name.clone(), line, literal));
        }
    }
    assert!(out.len() > 1000, "only {} literals found", out.len());
    out
}

/// True for a text; a path in a serde attribute (`Option::is_none`) is none.
fn is_text(literal: &str) -> bool {
    let path = literal.contains("::") && !literal.contains(' ');
    !path && reads_as_text(literal)
}

#[test]
fn no_text_is_written_in_the_code_of_a_moved_file() {
    let code = code();
    let wrong: Vec<String> = code
        .iter()
        .filter(|(file, _, s)| is_text(s) && !NOT_YET.contains(&file.as_str()))
        .map(|(file, line, s)| format!("{file}:{line}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to src/text/en.rs:\n{}",
        wrong.join("\n")
    );
    for known in NOT_YET {
        let still = code.iter().any(|(f, _, s)| f == known && is_text(s));
        assert!(still, "{known} has no text in its code: take it out");
    }
}

#[test]
fn every_id_in_the_code_has_a_text_and_every_text_is_used() {
    let ids: BTreeSet<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, _, s)| s.as_str()).collect();
    for (file, line, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || "._".contains(c));
        if shaped && groups.contains(&group(s)) {
            assert!(ids.contains(s.as_str()), "{file}:{line}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

#[test]
fn the_catalogs_are_well_formed() {
    let problems = CATALOGS.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A placeholder that the code does not fill stays in the text, so no finding may show one.
#[test]
fn every_placeholder_of_a_finding_is_filled() {
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability/parts");
    let settings = machinability::Settings {
        // Exercise coolant text too: flood satisfies every material and yields no finding.
        coolant: machinability::coolant::Coolant::Dry,
        directions: machinability::settings::parse_directions("6").expect("directions"),
        ..Default::default()
    };
    let mut seen = 0;
    for entry in std::fs::read_dir(parts).expect("parts") {
        let path = entry.expect("entry").path();
        let path = path.to_string_lossy();
        if !path.ends_with(".brep.json") {
            continue;
        }
        let a = machinability::analyze_file(&path, &settings).expect("analysis");
        for f in &a.report.findings {
            let text = format!("{f:?}");
            for name in CATALOGS
                .english
                .iter()
                .flat_map(|(_, t)| findings::catalog::placeholders(t))
            {
                assert!(!text.contains(&format!("{{{name}}}")), "{path}: {text}");
            }
            seen += 1;
        }
    }
    assert!(seen > 50, "only {seen} findings");
}

#[test]
fn texts_are_english_until_a_caller_gives_a_language() {
    assert_eq!(language(), "en");
    assert_eq!(
        tf("wall.what", &[("face", &3), ("t", &"0.50")]),
        "face 3 is 0.50 mm thick"
    );
    assert_eq!(
        CATALOGS.text("de", "corner.sharp.measure"),
        "inside radius 0 mm"
    );
}
