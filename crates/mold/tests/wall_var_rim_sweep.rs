//! Provenance: our own sweep for the reviews of CamCraftLabs#1252. The ignored test prints one line per
//! run (part, pull, material, spacing, finding) of MOLD-WALL-VAR for wheels, low rims and cups with a
//! foot ring, all with thinner tips, turned and drawn straight, so that two commits can be compared
//! line by line: `cargo test --release -p mold --test wall_var_rim_sweep -- --ignored --nocapture`.
mod turned_parts;

use machinability::brep::Brep;
use mold::Settings;
use turned_parts::{prism, turned};

/// The section of a ring on the plate from (4, 0) to (18, `t`): `wide` at its foot and `up` high over
/// the plate, `down` high under it; each half slopes on its inner side to a tip 0.8 times as wide.
fn rim(t: f64, wide: f64, up: f64, down: f64) -> Vec<[f64; 2]> {
    let (foot, tip) = (18.0 - wide, 18.0 - 0.8 * wide);
    let mut out = vec![[4.0, 0.0]];
    if down > 0.0 {
        out.extend([[foot, 0.0], [foot, -0.3 * down]]);
        out.extend([[tip, -0.7 * down], [tip, -down]]);
    }
    out.extend([[18.0, -down], [18.0, t + up]]);
    if up > 0.0 {
        out.extend([[tip, t + up], [tip, t + 0.7 * up]]);
        out.extend([[foot, t + 0.3 * up], [foot, t]]);
    }
    out.push([4.0, t]);
    out
}

/// A cup 15 mm tall with wall and floor of `t`, and a foot ring `wide` and `high` under it.
fn cup(t: f64, wide: f64, high: f64) -> Vec<[f64; 2]> {
    let mut out = rim(t, wide, 0.0, high);
    out.truncate(out.len() - 2);
    out.extend([[18.0, 15.0], [18.0 - t, 15.0], [18.0 - t, t], [4.0, t]]);
    out
}

/// The outlines of the sweep, by name.
fn outlines() -> Vec<(String, Vec<[f64; 2]>)> {
    let mut out = Vec::new();
    for t in [1.5, 2.0, 2.5] {
        for k in [1.2, 1.3, 1.5, 1.7] {
            let w = k * t;
            for h in [0.4, 0.5, 0.75] {
                out.push((format!("low {t} {k} {h}"), rim(t, w, h * w, 0.0)));
                out.push((format!("cup {t} {k} {h}"), cup(t, w, h * w)));
                out.push((format!("wheel {t} {k} {h}"), rim(t, w, h * w, h * w)));
            }
            out.push((format!("uneven {t} {k}"), rim(t, w, 0.75 * w, 0.4 * w)));
        }
    }
    out
}

/// The finding of one run.
fn found(part: &Brep, pull: [f64; 3], spacing: f64) -> String {
    let s = Settings {
        material: "pp".into(),
        spacing,
        pull,
        ..Settings::default()
    };
    match mold::check("part", part, &s) {
        Ok(c) => (c.report.findings.iter())
            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
            .map(|f| f.why.measured.clone().unwrap_or_default())
            .collect::<Vec<_>>()
            .join(" | "),
        Err(e) => format!("error: {e}"),
    }
}

/// The lines of one outline.
fn lines(name: &str, outline: &[[f64; 2]]) -> Vec<String> {
    let mut parts = vec![("straight".to_string(), prism(outline, 20.0))];
    parts.extend([48, 64, 96, 124, 128, 160].map(|n| (format!("{n} steps"), turned(outline, n))));
    let mut out = Vec::new();
    for (how, part) in &parts {
        for (pull, way) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
            for spacing in [1.0, 0.7] {
                let found = found(part, way, spacing);
                out.push(format!("RIM\t{name}\t{how}\t{pull}\t{spacing}\t{found}"));
            }
        }
    }
    out
}

#[test]
#[ignore = "a sweep to compare two commits; prints one line per run"]
fn print_the_rims() {
    let all = outlines();
    let out: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..6)
            .map(|k| {
                let mine = all.iter().skip(k).step_by(6);
                s.spawn(move || mine.flat_map(|(n, o)| lines(n, o)).collect::<Vec<_>>())
            })
            .collect();
        (runs.into_iter())
            .flat_map(|r| r.join().expect("a run"))
            .collect()
    });
    for line in out {
        println!("{line}");
    }
}
