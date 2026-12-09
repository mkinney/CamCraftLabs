//! The label-suggestion file of CamCraftLabs#117: the check's verdict as a
//! JSON report with one suggested label. Shadow mode: the file is the output,
//! nothing is posted on CamCraft PRs, and the maintainer decides. The label
//! names are CamCraft's own (docs/process/review.md); our own format.

use std::path::Path;

use serde::Serialize;

use crate::report::{Report, Transition, Verdict};

/// The CamCraft label a carried-over review keeps: `clean-head` marks a head
/// that carries a clean counted review (CamCraft's review law).
pub const LABEL_CLEAN_HEAD: &str = "clean-head";

/// The file the `check --out` command writes; `schema` grows with a breaking
/// change to these fields.
#[derive(Serialize)]
pub struct Suggestion {
    pub tool: &'static str,
    pub schema: u32,
    pub verdict: Verdict,
    /// None when no CamCraft label fits the answer.
    pub suggested_label: Option<&'static str>,
    pub note: String,
    pub report: Report,
}

/// The suggestion for one report: `clean-head` when the PR's own diff is
/// unchanged, nothing otherwise. A changed diff is not a blocker: whether an
/// old review still counts on it is CamCraft's review law's call (class
/// MECHANICAL keeps it, class DELTA or NEW CODE does not), and this
/// deterministic check does not classify; suggesting `needs-rework` would name
/// a blocker that was not found.
pub fn suggestion(report: &Report) -> Suggestion {
    let (suggested_label, note) = match report.verdict {
        Verdict::Unchanged => (Some(LABEL_CLEAN_HEAD), unchanged_note(report.transition)),
        Verdict::Changed => (
            None,
            "The PR's own diff changed between the two heads; whether a clean review of the old head still counts on the new head is CamCraft's review law's call (a head that follows in class MECHANICAL keeps it, class DELTA or NEW CODE does not), and this check does not classify. No label is suggested.".to_string(),
        ),
        Verdict::CannotTell => (
            None,
            format!("The check cannot tell: {}. A person must judge.", report.reason),
        ),
    };
    Suggestion {
        tool: "patch-id-check",
        schema: 1,
        verdict: report.verdict,
        suggested_label,
        note,
        report: report.clone(),
    }
}

/// The note of an unchanged report. A head that only moved forward with the
/// same own patches is class SAME in CamCraft's review law (a clean merge of
/// main keeps its review); a rewritten history names no class, so a person
/// confirms the carry-over. Source: CamCraft's docs/process/review.md, read
/// through its own words; the mapping is our own.
fn unchanged_note(transition: Option<Transition>) -> String {
    match transition {
        Some(Transition::Forward) => "The PR's own diff is unchanged between the two heads and the head only moved forward: a clean review of the old head counts on the new head (class SAME in CamCraft's review law, a clean merge of main keeps its review). Shadow mode: nothing is posted, the maintainer decides.".to_string(),
        Some(Transition::Rewrite) => "The history was rewritten, but the PR's own diff is the same patches; CamCraft's review law names no class for a rebase, so a person confirms the carry-over. Shadow mode: nothing is posted, the maintainer decides.".to_string(),
        None => "The PR's own diff is unchanged between the two heads. Shadow mode: nothing is posted, the maintainer decides.".to_string(),
    }
}

/// Writes the suggestion as pretty JSON with a trailing newline; the same
/// inputs always give the same bytes (no timestamps in the file). The parent
/// directory is created when it is missing.
pub fn write(path: &Path, s: &Suggestion) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create `{}`: {e}", dir.display()))?;
    }
    let json = serde_json::to_string_pretty(s)
        .map_err(|e| format!("cannot encode the suggestion: {e}"))?;
    std::fs::write(path, format!("{json}\n"))
        .map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unchanged_note_names_the_class() {
        let fwd = unchanged_note(Some(Transition::Forward));
        assert!(fwd.contains("class SAME"));
        assert!(fwd.contains("moved forward"));
        let rw = unchanged_note(Some(Transition::Rewrite));
        assert!(rw.contains("names no class"));
        assert!(!rw.contains("class SAME"));
        let none = unchanged_note(None);
        assert!(none.contains("unchanged"));
    }
}
