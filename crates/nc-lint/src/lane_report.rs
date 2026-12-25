//! Markdown report of a lane run (CamCraftLabs#7): the result, the files per
//! rule set, the findings per file, the files not linted and the seeded faults.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::Severity;
use crate::lane::Lane;

impl Lane {
    /// Something was not checked: a program with no post family, or a part of a linted one. A
    /// family with no rule set yet is a recorded choice of the family table, and is counted in
    /// the report.
    pub fn incomplete(&self) -> bool {
        self.files
            .iter()
            .any(|f| !f.mapped || !f.unchecked.is_empty())
    }

    /// The result in one word.
    pub fn result(&self) -> &'static str {
        match (self.failed(), self.incomplete()) {
            (true, _) => "FAIL",
            (false, true) => "INCOMPLETE",
            (false, false) => "PASS",
        }
    }

    /// One line for each linted program with a part that was not checked.
    pub fn unchecked_lines(&self) -> impl Iterator<Item = String> + '_ {
        self.files.iter().filter_map(|f| {
            let first = f.unchecked.first()?;
            Some(format!(
                "{}: not checked: {} blocks, the first at line {}: {}",
                f.path,
                f.unchecked.len(),
                first.line,
                first.reason
            ))
        })
    }
}

/// Renders the report. `label` names the checkout (for example a commit id).
pub fn render(lane: &Lane, label: &str) -> String {
    let mut s = String::new();
    let linted = lane.files.iter().filter(|f| f.rules.is_some()).count();
    let caught = lane.seeds.iter().filter(|x| x.caught).count();
    let _ = writeln!(s, "# nc-lint lane report\n");
    let _ = writeln!(s, "- CamCraft: {label}");
    let _ = writeln!(s, "- Result: **{}**", lane.result());
    let _ = writeln!(
        s,
        "- Programs: {} found, {linted} linted, {} error and {} warning findings",
        lane.files.len(),
        lane.errors(),
        lane.warnings()
    );
    let _ = writeln!(
        s,
        "- Seeded faults: {caught} of {} caught\n",
        lane.seeds.len()
    );

    s.push_str(
        "## Files per rule set\n\n| Rule set | Files | Errors | Warnings |\n|---|---|---|---|\n",
    );
    let mut per_set: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for f in lane.files.iter() {
        if let Some(id) = &f.rules {
            let e = per_set.entry(id).or_default();
            e.0 += 1;
            for x in &f.findings {
                match x.severity {
                    Severity::Error => e.1 += 1,
                    Severity::Warning => e.2 += 1,
                }
            }
        }
    }
    for (id, (n, e, w)) in &per_set {
        let _ = writeln!(s, "| {id} | {n} | {e} | {w} |");
    }

    s.push_str("\n## Findings per file\n\n");
    s.push_str(
        "Every linted program, with its number of findings; the findings follow the table.\n\n",
    );
    s.push_str("| File | Rule set | Findings |\n|---|---|---|\n");
    for f in lane.files.iter() {
        if let Some(id) = &f.rules {
            let _ = writeln!(s, "| {} | {id} | {} |", f.path, f.findings.len());
        }
    }
    s.push('\n');
    for f in lane.files.iter().filter(|f| !f.findings.is_empty()) {
        let _ = writeln!(s, "### {}\n", f.path);
        for x in &f.findings {
            let sev = match x.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            let _ = writeln!(
                s,
                "- line {}: {sev}[{}] {} (source: {})",
                x.line, x.rule, x.message, x.source
            );
        }
        s.push('\n');
    }

    s.push_str("## Not checked\n\nParts of linted programs that no rule looked at.\n\n");
    for l in lane.unchecked_lines() {
        let _ = writeln!(s, "- {l}");
    }
    s.push_str("\n## Not linted\n\n");
    s.push_str("Programs whose post family has no rule set yet, counted by family. ");
    s.push_str(
        "A program that no family matches is listed by name: add it to `lane/families.toml`.\n\n",
    );
    let mut skipped: BTreeMap<&str, usize> = BTreeMap::new();
    for f in lane.files.iter().filter(|f| f.mapped && f.rules.is_none()) {
        *skipped.entry(&f.note).or_default() += 1;
    }
    s.push_str("| Family | Files |\n|---|---|\n");
    for (note, n) in &skipped {
        let _ = writeln!(s, "| {note} | {n} |");
    }
    let unmapped: Vec<&str> = lane
        .files
        .iter()
        .filter(|f| !f.mapped)
        .map(|f| f.path.as_str())
        .collect();
    let _ = writeln!(s, "\nNot mapped: {}", unmapped.len());
    for p in unmapped {
        let _ = writeln!(s, "- {p}");
    }

    s.push_str("\n## Seeded faults\n\n");
    s.push_str(
        "Each fault goes into an in-memory copy of a real program; the lane must fail on it.\n\n",
    );
    s.push_str("| Rule | File | Fault | Caught | Detail |\n|---|---|---|---|---|\n");
    for x in &lane.seeds {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            x.fault.rule,
            x.fault.file,
            x.fault.what,
            if x.caught { "yes" } else { "**no**" },
            x.detail.replace('|', "\\|")
        );
    }
    s
}
