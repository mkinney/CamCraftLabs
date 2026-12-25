//! The made-up parts of the corner relief (CamCraftLabs#1285) and their plans, for relieve.rs and
//! relieve_words.rs. Provenance: our own code.

use machinability::Settings;
use machinability::fix::{self as core_fix, Pick, SHARP_CORNER, Target};
use machinability::relief::{self, Options, Plan};
use machinability_plugin::relieve::{self, Start};
use serde_json::json;

pub fn step(name: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/relief/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

pub fn settings(name: &str) -> Settings {
    let mut s = Settings::default();
    if name == "leaning" {
        let (dirs, _) = machinability_plugin::options::settings(&json!({"directions": "3+2"}))
            .map(|s| (s.directions.clone(), s))
            .expect("3+2");
        s.directions = dirs;
    }
    s
}

pub fn start(name: &str) -> Start {
    relieve::start(&step(name), &settings(name), &[]).expect("start")
}

pub fn plan(p: &Start, o: Options) -> Plan {
    relief::plan(&p.brep, &p.before, &Pick::All, &o, &p.s).expect("plan")
}

#[allow(dead_code)] // relieve_words.rs has no use for it
pub fn targets(p: &Start) -> Vec<Target> {
    core_fix::targets(&p.brep, &p.before, SHARP_CORNER, &Pick::All).expect("targets")
}
