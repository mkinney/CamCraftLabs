//! Temporary: the small-radius step of each stored part, before and after CamCraftLabs#1402.
//! Provenance: our own tests.

use machinability::Settings;
use machinability_plugin::growroom::BY_AREA;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

fn parts(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            parts(&p, out);
        } else if p.extension().is_some_and(|x| x == "step") {
            out.push(p);
        }
    }
}

#[test]
fn compare() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability");
    let mut files = vec![];
    parts(&root, &mut files);
    files.sort();
    let mut err = std::io::stderr();
    let (mut rows, mut changed, mut unread) = (0, 0, 0);
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let name = f.strip_prefix(&root).unwrap().display().to_string();
        for radius in [3.0, 6.0, 12.0] {
            let s = Settings {
                tool_min_radius: radius,
                ..Settings::default()
            };
            let steps = |by_area: bool| {
                BY_AREA.store(by_area, Ordering::Relaxed);
                let rated = machinability_plugin::rate(&text, &s, &["Part".to_string()], &[]);
                let list = rated.ok()?.model.steps?.list;
                let small = list
                    .into_iter()
                    .filter(|s| s.rule_id == "MACH-SMALL-RADIUS");
                Some(small.map(|s| (s.ways, s.blocked)).collect::<Vec<_>>())
            };
            let (Some(before), Some(after)) = (steps(true), steps(false)) else {
                unread += 1;
                continue;
            };
            rows += before.len();
            if before != after {
                changed += 1;
                writeln!(err, "COMPARE {name} R{radius}: {before:?} -> {after:?}").unwrap();
            }
        }
    }
    let n = files.len();
    writeln!(
        err,
        "COMPARE {n} files, {rows} small-radius rows, {changed} changed, {unread} not rated"
    )
    .unwrap();
}
