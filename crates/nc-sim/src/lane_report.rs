//! Markdown report of a lane run. Provenance: our own format.

use std::fmt::Write;

use crate::compare::Verdict;
use crate::issue::Outcome;
use crate::lane::Lane;

/// The report text; `label` says which CamCraft commit was read.
pub fn markdown(lane: &Lane, label: &str, machine: &str) -> String {
    let mut s = String::new();
    let count = |o: Outcome| lane.programs.iter().filter(|p| p.run.outcome == o).count();
    let agree = lane
        .programs
        .iter()
        .filter(|p| matches!(p.verdict, Some(Verdict::Agree { .. })))
        .count();
    let _ = writeln!(s, "# nc-sim lane: {machine}\n");
    let _ = writeln!(s, "- source: {label}");
    let _ = writeln!(s, "- programs: {}", lane.programs.len());
    let _ = writeln!(s, "- accepted: {}", count(Outcome::Accepted));
    let _ = writeln!(s, "- refused: {}", count(Outcome::Refused));
    let _ = writeln!(s, "- not simulated: {}", count(Outcome::NotSimulated));
    let _ = writeln!(s, "- agree with rs274 (same outcome, same path): {agree}");
    let _ = writeln!(s, "- differences not explained: {}", lane.unexplained());
    let _ = writeln!(
        s,
        "- seeded faults caught: {} of {}\n",
        lane.seeds.len() - lane.missed_seeds(),
        lane.seeds.len()
    );
    let _ = writeln!(
        s,
        "| program | simulator | rs274 | findings |\n|---|---|---|---|"
    );
    for p in &lane.programs {
        let sim = match p.run.outcome {
            Outcome::Accepted => "accepted".to_string(),
            Outcome::Refused => "refused".to_string(),
            Outcome::NotSimulated => format!(
                "not simulated ({})",
                p.run.not_simulated.as_ref().map_or("", |n| n.1.as_str())
            ),
        };
        let rs = match (&p.verdict, &p.explained) {
            (None, _) => "-".to_string(),
            (Some(Verdict::Agree { moves }), _) => format!("agree ({moves} moves)"),
            (Some(Verdict::Skipped(_)), _) => "skipped".to_string(),
            (Some(v), Some(id)) => format!("differs, explained by {id}: {v:?}"),
            (Some(v), None) => format!("DIFFERS: {v:?}"),
        };
        let findings = if p.run.issues.is_empty() {
            "-".to_string()
        } else {
            p.run
                .issues
                .iter()
                .map(|i| format!("{} line {}", i.rule_id, i.line))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(s, "| `{}` | {sim} | {rs} | {findings} |", p.path);
    }
    let _ = writeln!(s, "\n## Seeded faults\n");
    for f in &lane.seeds {
        let reader = match &f.reader {
            None => String::new(),
            Some((got, ok)) => format!(
                "; rs274 {got}{}{}",
                if *ok {
                    ""
                } else {
                    " (NOT AS THE FAULT FILE EXPECTS)"
                },
                f.fault
                    .reader_note
                    .as_ref()
                    .map_or(String::new(), |n| format!(" - {n}"))
            ),
        };
        let _ = writeln!(
            s,
            "- {} `{}` ({}): {}{reader}",
            if f.caught { "caught" } else { "MISSED" },
            f.fault.rule,
            f.fault.what,
            f.detail
        );
    }
    s
}
