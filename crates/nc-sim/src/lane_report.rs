//! Markdown report of a lane run: outcome, rs274 comparison, cycle time and collision
//! check per program. Provenance: our own format.

use std::collections::BTreeSet;
use std::fmt::Write;

use crate::compare::Verdict;
use crate::issue::Outcome;
use crate::lane::{Lane, ProgramResult};
use crate::report::show_seconds;

/// The cycle-time cell: the estimate, or "not simulated" with the lower bound.
fn cycle_cell(p: &ProgramResult) -> String {
    let Some(ct) = &p.cycle else {
        return "-".to_string();
    };
    match (ct.seconds, ct.lower_bound_s) {
        (Some(s), _) => show_seconds(s),
        (None, Some(b)) => format!("not simulated (at least {})", show_seconds(b)),
        (None, None) => "not simulated".to_string(),
    }
}

/// The collision cell: `clear`, the hits, or `not simulated`.
fn collision_cell(p: &ProgramResult) -> String {
    let col = &p.collision;
    if col.issues.is_empty() {
        let word = if col.checked() {
            "clear"
        } else {
            "not simulated"
        };
        return word.to_string();
    }
    col.issues
        .iter()
        .map(|i| format!("**{}**", i.what))
        .collect::<Vec<_>>()
        .join("; ")
}

/// The summary lines for the cycle time and the collision check, with each reason for
/// "not simulated" written once rather than in every row.
fn motion_summary(s: &mut String, lane: &Lane) {
    let accepted: Vec<&ProgramResult> =
        lane.programs.iter().filter(|p| p.cycle.is_some()).collect();
    let timed = accepted
        .iter()
        .filter(|p| p.cycle.as_ref().is_some_and(|c| c.seconds.is_some()))
        .count();
    let _ = writeln!(
        s,
        "- cycle time estimated: {timed} of {} accepted",
        accepted.len()
    );
    let why: BTreeSet<&str> = accepted
        .iter()
        .filter_map(|p| p.cycle.as_ref())
        .flat_map(|c| c.not_simulated.iter().map(String::as_str))
        .collect();
    for w in why {
        let _ = writeln!(s, "  - cycle time not simulated: {w}");
    }
    let checked = lane
        .programs
        .iter()
        .filter(|p| p.collision.checked())
        .count();
    let _ = writeln!(
        s,
        "- collision checked: {checked} of {}; programs with a collision: {}",
        lane.programs.len(),
        lane.collided()
    );
    let why: BTreeSet<&str> = lane
        .programs
        .iter()
        .filter(|p| p.run.outcome == Outcome::Accepted && !p.collision.checked())
        .flat_map(|p| p.collision.not_simulated.iter().map(String::as_str))
        .collect();
    for w in why {
        let _ = writeln!(s, "  - collision not simulated: {w}");
    }
}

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
    let _ = writeln!(s, "- with a part not checked: {}", lane.incomplete());
    for p in &lane.programs {
        for (line, why) in &p.run.not_checked {
            let _ = writeln!(s, "  - `{}` line {line}: {why}", p.path);
        }
    }
    let _ = writeln!(s, "- agree with rs274 (same outcome, same path): {agree}");
    let _ = writeln!(s, "- differences not explained: {}", lane.unexplained());
    motion_summary(&mut s, lane);
    let _ = writeln!(
        s,
        "- seeded faults caught: {} of {}\n",
        lane.seeds.len() - lane.missed_seeds(),
        lane.seeds.len()
    );
    let _ = writeln!(
        s,
        "| program | simulator | rs274 | cycle time | collision | findings |\n|---|---|---|---|---|---|"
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
        let all: Vec<String> = p
            .run
            .issues
            .iter()
            .chain(&p.collision.issues)
            .map(|i| format!("{} line {}", i.rule_id, i.line))
            .collect();
        let findings = if all.is_empty() {
            "-".to_string()
        } else {
            all.join(", ")
        };
        let _ = writeln!(
            s,
            "| `{}` | {sim} | {rs} | {} | {} | {findings} |",
            p.path,
            cycle_cell(p),
            collision_cell(p)
        );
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
