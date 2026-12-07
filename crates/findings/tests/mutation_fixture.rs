//! The findings of the mutation check (CamCraftLabs#55) must pass the shared form.
//! The golden file is written by `mutation/make_golden.py` from one seeded case of
//! each kind of surviving mutant. Original test; no outside source.

use findings::{Report, Severity};

const GOLDEN: &str = include_str!("../../../mutation/fixtures/report.json");

#[test]
fn every_mutation_finding_passes_validate() -> Result<(), String> {
    let report = Report::from_json(GOLDEN)?;
    assert_eq!(report.findings.len(), 9, "one seeded finding for each kind");
    for f in &report.findings {
        f.validate()?;
        assert_eq!(f.tool, "mutation-check");
        assert!(f.rule_id.starts_with("mutation.survived."), "{}", f.rule_id);
    }
    Ok(())
}

/// The real findings of the replay (docs/mutation-check.md) pass the form too.
#[test]
fn every_replay_finding_passes_validate() -> Result<(), String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mutation/replay");
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry
            .map_err(|e| e.to_string())?
            .path()
            .join("findings.json");
        if !path.exists() {
            continue;
        }
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for f in Report::from_json(&json)?.findings {
            f.validate()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            seen += 1;
        }
    }
    assert_eq!(seen, 27, "the replay table lists 27 surviving mutants");
    Ok(())
}

#[test]
fn safety_paths_come_first() -> Result<(), String> {
    let report = Report::from_json(GOLDEN)?;
    let first_note = report
        .findings
        .iter()
        .position(|f| f.severity == Severity::Note);
    let last_costly = report
        .findings
        .iter()
        .rposition(|f| f.severity == Severity::Costly);
    match (last_costly, first_note) {
        (Some(c), Some(n)) => assert!(c < n, "a costly finding comes after a note"),
        _ => return Err("the golden file needs a costly and a note finding".into()),
    }
    Ok(())
}
