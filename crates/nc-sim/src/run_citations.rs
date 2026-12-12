//! Motion calibration values whose source is a timed run (CamCraftLabs#178 done-means 3):
//! each cited run must be a real, timed record of the machine's own runs folder.
//! Provenance: our own check; the record format is `run_record` (CamCraftLabs#99).

use std::path::Path;

use crate::machine::{Basis, Machine};
use crate::run_record::RunRecord;

/// A motion calibration value whose source is a run record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    /// The value, as `motion.<name>`.
    pub param: String,
    /// The record, as a path from the repository root.
    pub record: String,
}

const RUNS_DIR: &str = "data/machine-runs/";

/// Every motion value whose `source` names a run record (`data/machine-runs/…`). Each
/// one must be a calibration value, and each named record must exist under `root`, sit
/// directly in `records` (the machine's own runs folder, so a value is never fitted to
/// another machine's run), be a real run (not a sample) and have a recorded cycle time
/// taken with both overrides at 100 percent. Anything else is an error.
pub fn cited_runs(root: &Path, records: &Path, machine: &Machine) -> Result<Vec<Citation>, String> {
    let mut out = Vec::new();
    for (name, p) in machine.motion.named() {
        let param = format!("motion.{name}");
        let mut rest = p.source.as_str();
        while let Some(at) = rest.find(RUNS_DIR) {
            let tail = &rest[at..];
            let end = tail
                .find(|c: char| c.is_whitespace() || ",;)]\"'`".contains(c))
                .unwrap_or(tail.len());
            let record = tail[..end].trim_end_matches('.').to_string();
            rest = &tail[end..];
            let bad = |why: &str| Err(format!("{param}: source names `{record}`, {why}"));
            if p.basis != Basis::Calibration {
                return bad("but only a calibration value can come from a run");
            }
            if !record.ends_with(".toml") || record.contains("..") {
                return bad(
                    "which is not a run record file (data/machine-runs/<machine>/<file>.toml)",
                );
            }
            let path = root.join(&record);
            let Ok(text) = std::fs::read_to_string(&path) else {
                return bad("which does not exist");
            };
            if !same_dir(path.parent(), records) {
                return bad(&format!(
                    "which is not a run of this machine (its runs are in {})",
                    records.display()
                ));
            }
            let run = match RunRecord::from_toml(&text) {
                Ok(run) => run,
                Err(e) => return bad(&format!("which does not parse: {e}")),
            };
            if run.sample {
                return bad("which is a sample, not a real run");
            }
            if run.cycle_time_s.is_none() {
                return bad("which has no recorded cycle time");
            }
            if let Some(why) = run.time_not_comparable() {
                return bad(&format!("which cannot calibrate a value: {why}"));
            }
            out.push(Citation {
                param: param.clone(),
                record,
            });
        }
    }
    Ok(out)
}

/// True when `dir` and `records` are the same folder on disk.
fn same_dir(dir: Option<&Path>, records: &Path) -> bool {
    let (Some(dir), Ok(records)) = (dir, records.canonicalize()) else {
        return false;
    };
    dir.canonicalize().is_ok_and(|d| d == records)
}
