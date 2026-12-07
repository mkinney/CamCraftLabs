#![allow(dead_code)] // each test file uses part of these helpers

//! Shared helpers for the nc-sim tests: the real 770MX rules and machine file.

use std::path::PathBuf;

use nc_sim::{Machine, Rules, Run, load, simulate};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn rules_and_machine() -> (Rules, Machine) {
    load(
        &root().join("machines/tormach-770mx.toml"),
        &root().join("data/ncfacts"),
    )
    .expect("the 770MX rules load from data/ncfacts")
}

/// A program preamble: inch, XY plane, absolute, a tool loaded with a feed rate.
pub const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nT1 M6\nG43 H1\nS3000 M3\nF20\n";

pub fn run(body: &str) -> Run {
    let (rules, machine) = rules_and_machine();
    simulate(&format!("{HEAD}{body}\nM30\n"), &rules, &machine)
}

pub fn refusal(run: &Run) -> Option<&str> {
    run.issues
        .iter()
        .find(|i| i.refusal)
        .map(|i| i.rule_id.as_str())
}
