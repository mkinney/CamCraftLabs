//! Replays every stored input of `corpus/<target>/`. Two folders:
//! `corpus/<target>/` holds inputs that must pass (seeds and fixed crashes: each
//! is a regression test); `known/<target>/` holds inputs that crash CamCraft
//! today (see `docs/never-crash.md`, "Triage"): each must still fail (a `slow-*` file by a hang, any other by a panic or a property), so that a
//! fix upstream shows up here as a test to move to `corpus/`.
//!
//! Provenance: our own harness.

use never_crash::guard::{Failure, default_limit, run};
use never_crash::{TARGETS, target};
use std::path::Path;

fn inputs(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_file()
            && let Ok(data) = std::fs::read(&path)
        {
            out.push((path.display().to_string(), data));
        }
    }
    out.sort();
    out
}

#[test]
fn every_stored_input_passes() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let mut failed = Vec::new();
    let mut count = 0;
    for (name, f) in TARGETS {
        for (file, data) in inputs(&base.join(name)) {
            count += 1;
            if let Err(e) = run(*f, &data, default_limit()) {
                failed.push(format!("{file}: {e}"));
            }
        }
    }
    assert!(count > 0, "the corpus is empty");
    assert!(
        failed.is_empty(),
        "corpus inputs that fail:\n{}",
        failed.join("\n")
    );
}

#[test]
fn every_known_crash_still_fails() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("known");
    let mut fixed = Vec::new();
    for (name, _) in TARGETS {
        let Some(f) = target(name) else { continue };
        for (file, data) in inputs(&base.join(name)) {
            // A file named `slow-*` must still hang; any other must fail by
            // a panic or a property, not by a hang on a slow runner.
            let slow = file
                .rsplit('/')
                .next()
                .is_some_and(|n| n.starts_with("slow"));
            let still = match run(f, &data, std::time::Duration::from_secs(2)) {
                Ok(()) => false,
                Err(Failure::Hang(_)) => slow,
                Err(_) => !slow,
            };
            if !still {
                fixed.push(file);
            }
        }
    }
    assert!(
        fixed.is_empty(),
        "these known crashes no longer fail; move them to corpus/:\n{}",
        fixed.join("\n")
    );
}

#[test]
fn every_target_has_a_seed() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    for (name, _) in TARGETS.iter().filter(|(n, _)| !n.ends_with("_strict")) {
        assert!(
            !inputs(&base.join(name)).is_empty(),
            "target {name} has no input in corpus/{name}/"
        );
    }
}
