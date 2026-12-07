//! Reader for the output of Grbl's own parser, run headless as an external
//! program in a container (the validator of the `grbl-sim` project, see
//! `lane/grbl-validate-run.sh`): the response of Grbl to each line it was sent
//! (`ok`, `error:N`) and the machine position in steps (1/250 mm) after each
//! line that moved it. The older streamed simulator wrote the position at the
//! end of each planner block in the same layout. Both are turned into a
//! [`CanonRun`], so that the same comparison and noise list as for the rs274
//! read-back apply.
//!
//! Provenance: the output layout was read from the program's own run on test
//! programs (CamCraftLabs#26); Grbl's response format is in the public Grbl v1.1
//! wiki (error codes, `ok`). Nothing is taken from the program's source.

use crate::canon::{CanonError, CanonKind, CanonMove, CanonRun};

/// Grbl's default steps per mm (`$100`, `$101`, `$102`), which the simulator uses.
pub const STEPS_PER_MM: f64 = 250.0;

/// Builds a run from the simulator output.
///
/// * `program` is the text that was sent, one response per line.
/// * `responses` is the simulator's response file.
/// * `blocks` is its block file: `x, y, z, speed` per planner block, in steps.
/// * `scale` converts mm to program units (1.0 for G21, 1/25.4 for G20).
///
/// A move has kind [`CanonKind::Unknown`]: the block file holds positions only.
pub fn parse(program: &str, responses: &str, blocks: &str, scale: f64) -> CanonRun {
    let mut run = CanonRun::default();
    for line in blocks.lines() {
        let nums: Vec<f64> = line
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if let [x, y, z, ..] = nums[..] {
            run.moves.push(CanonMove {
                kind: CanonKind::Unknown,
                end: [
                    x / STEPS_PER_MM * scale,
                    y / STEPS_PER_MM * scale,
                    z / STEPS_PER_MM * scale,
                    0.0,
                    0.0,
                    0.0,
                ],
                feed: 0.0,
                arc: None,
            });
        }
    }
    let lines: Vec<&str> = program.lines().collect();
    let answers: Vec<&str> = responses
        .lines()
        .map(str::trim)
        .filter(|l| *l == "ok" || l.starts_with("error:"))
        .collect();
    for (i, a) in answers.iter().enumerate() {
        if let (true, Some(line)) = (a.starts_with("error:"), lines.get(i)) {
            run.errors.push(CanonError {
                message: (*a).to_string(),
                block: line.trim().to_string(),
            });
        }
    }
    if answers.len() != lines.len() {
        run.errors.push(CanonError {
            message: format!(
                "harness: {} responses for {} lines sent",
                answers.len(),
                lines.len()
            ),
            block: lines
                .last()
                .map(|l| l.trim().to_string())
                .unwrap_or_default(),
        });
    }
    run
}

/// Mm to program units: G20 anywhere in the program means inches.
pub fn unit_scale(program: &str) -> f64 {
    let inch = crate::token::tokenize(program)
        .iter()
        .any(|b| b.has_code(('G', 200)));
    if inch { 1.0 / 25.4 } else { 1.0 }
}

#[cfg(test)]
#[path = "grbl_sim_tests.rs"]
mod tests;
