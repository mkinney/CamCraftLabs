//! nc-sim: a data-driven simulator of an NC control. The rules of the control come
//! from ncfacts, the limits of the machine from a machine file, and the result is
//! checked against LinuxCNC's `rs274` (an external program) and seeded faults.
//! First machine: Tormach 770MX with PathPilot (CamCraftLabs#46).

pub mod checks;
pub mod collision;
mod collision_sample;
pub mod compare;
pub mod cycle_runs;
pub mod cycles;
pub mod events;
pub mod execute;
mod feed_limit;
mod frames;
pub mod geometry;
pub mod interp;
pub mod issue;
pub mod lane;
pub mod lane_report;
pub mod machine;
pub mod motion;
pub mod motion_facts;
pub mod report;
pub mod rules;
pub mod run_citations;
pub mod run_record;
pub mod settle;
pub mod setup;
pub mod timing;
pub mod trajectory;
pub mod travel;

pub use interp::simulate;
pub use issue::{Blend, Event, EventKind, Frame, Issue, Move, MoveKind, Outcome, Run};
pub use machine::Machine;
pub use rules::Rules;
pub use setup::Setup;
pub use timing::{CycleTime, cycle_time};

use std::path::Path;

/// Loads the rules and the machine for `machine_file`, with the facts of `facts_dir`.
pub fn load(machine_file: &Path, facts_dir: &Path) -> Result<(Rules, Machine), String> {
    let text = std::fs::read_to_string(machine_file)
        .map_err(|e| format!("{}: {e}", machine_file.display()))?;
    let machine = Machine::from_toml(&text)?;
    let facts = ncfacts::FactSet::load_dir(facts_dir).map_err(|e| e.to_string())?;
    let rules = Rules::from_facts(&facts, &machine.control, &machine.kind);
    if rules.support.is_empty() {
        return Err(format!(
            "no ncfacts for control `{}` in {}",
            machine.control,
            facts_dir.display()
        ));
    }
    Ok((rules, machine))
}
