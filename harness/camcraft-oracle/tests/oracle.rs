//! Cross-check: CamCraft's own functions against the independent `formulas` crate.
//! Provenance: data/formulas/formulas.jsonl (CamCraftLabs#20). Run with harness/run.sh.

use camcraft_geometry::dxf_profile::ProfileVertex;
use camcraft_geometry::profile_mesh::profile_chord_error;
use camcraft_motion::finishing3d::scallop_stepover as cc_scallop_stepover;
use camcraft_motion::load::{degrees_of_load, load_of_degrees};
use camcraft_oracle::{Row, Worst, rel, sweep, table};
use camcraft_tools::cutting::{feed_for, mean_chip, rpm_for};
use camcraft_tools::turning_data::rpm_at;
use formulas as f;
use std::f64::consts::PI;

/// Two values "agree" when they differ by no more than floating-point noise.
use formulas::check::AGREE;

fn scallop() -> Vec<Row> {
    // CamCraft: stepover for a cusp tolerance. Oracle: the exact inverse, and the cusp
    // that CamCraft's stepover really leaves on a flat floor.
    let (mut so, mut cusp) = (Worst::default(), Worst::default());
    for r in sweep(0.1, 12.5, 40) {
        // CamCraft refuses tol >= r/2 elsewhere (validate.rs reach ceiling); sweep below it.
        for k in sweep(1e-5, 0.4999, 60) {
            let tol = k * r;
            let got = cc_scallop_stepover(r, tol);
            let want = f::scallop_stepover(r, tol).unwrap_or(f64::NAN);
            so.see(rel(got, want), || format!("r={r:.3}, tol/r={k:.4}"));
            let left = f::scallop_height(r, got.min(2.0 * r)).unwrap_or(f64::NAN);
            cusp.see(rel(left, tol), || {
                format!("r={r:.3}, tol/r={k:.4}: cusp {:.4}*tol", left / tol)
            });
        }
    }
    let at = |k: f64| {
        let r = 1.0;
        let s = cc_scallop_stepover(r, k);
        let h = f::scallop_height(r, s).unwrap_or(f64::NAN);
        format!(
            "tol/r={k}: s={s:.5}, exact s={:.5}, cusp={:.5} (+{:.2}%)",
            f::scallop_stepover(r, k).unwrap_or(f64::NAN),
            h,
            100.0 * (h / k - 1.0)
        )
    };
    println!(
        "scallop samples (r = 1):\n  {}\n  {}\n  {}\n  {}",
        at(0.001),
        at(0.01),
        at(0.1),
        at(0.25)
    );
    vec![
        Row {
            formula: "scallop-ball-flat (inverse)",
            camcraft_fn: "motion::finishing3d::scallop_stepover",
            cases: so.cases,
            max_rel: so.max_rel,
            worst: so.at,
            note:
                "CamCraft uses sqrt(8 r tol), the small-cusp form; exact is 2 sqrt(2 r tol - tol^2)"
                    .into(),
        },
        Row {
            formula: "scallop-ball-flat (cusp left)",
            camcraft_fn: "motion::finishing3d::scallop_stepover",
            cases: cusp.cases,
            max_rel: cusp.max_rel,
            worst: cusp.at,
            note:
                "cusp the CamCraft stepover leaves, relative to the requested tol (always above it)"
                    .into(),
        },
    ]
}

fn engagement() -> Vec<Row> {
    let (mut fwd, mut inv) = (Worst::default(), Worst::default());
    for load in sweep(1e-6, 1.0, 400) {
        let got = degrees_of_load(load).to_radians();
        let want = f::engagement_angle(load, 1.0).unwrap_or(f64::NAN);
        fwd.see(rel(got, want), || format!("ae/D={load:.6}"));
    }
    for deg in sweep(0.01, 180.0, 400) {
        let got = load_of_degrees(deg);
        let want = f::width_for_angle(deg.to_radians(), 1.0).unwrap_or(f64::NAN);
        inv.see(rel(got, want), || format!("deg={deg:.4}"));
    }
    vec![
        Row {
            formula: "engagement-angle",
            camcraft_fn: "motion::load::degrees_of_load",
            cases: fwd.cases,
            max_rel: fwd.max_rel,
            worst: fwd.at,
            note: String::new(),
        },
        Row {
            formula: "engagement-angle (inverse)",
            camcraft_fn: "motion::load::load_of_degrees",
            cases: inv.cases,
            max_rel: inv.max_rel,
            worst: inv.at,
            note: String::new(),
        },
    ]
}

fn mean_chip_rows() -> Vec<Row> {
    let mut w = Worst::default();
    for fz in sweep(0.005, 0.4, 20) {
        for load in sweep(1e-4, 1.0, 200) {
            let got = mean_chip(fz, load).unwrap_or(f64::NAN);
            let phi = f::engagement_angle(load, 1.0).unwrap_or(f64::NAN);
            let want = f::mean_chip_thickness(fz, phi).unwrap_or(f64::NAN);
            w.see(rel(got, want), || format!("fz={fz:.4}, ae/D={load:.5}"));
        }
    }
    vec![Row {
        formula: "mean-chip-thickness",
        camcraft_fn: "tools::cutting::mean_chip",
        cases: w.cases,
        max_rel: w.max_rel,
        worst: w.at,
        note: "CamCraft writes 1 - cos(phi) as 2 ae/D".into(),
    }]
}

fn chord() -> Vec<Row> {
    // One arc edge of radius r and sweep theta, as a bulge vertex pair. CamCraft flattens it
    // into n = ceil(theta / 10 deg) clamped to [4, 72] chords (its own step rule) and reports
    // its sagitta plus a fixed 1e-6 mm dedup margin; the oracle gives r (1 - cos(theta/(2n))).
    const MARGIN: f64 = 1e-6;
    let mut w = Worst::default();
    for r in sweep(0.5, 400.0, 30) {
        for theta in sweep(0.05, 2.0 * PI - 0.05, 80) {
            let a = ProfileVertex {
                u: r,
                v: 0.0,
                bulge: (theta / 4.0).tan(),
            };
            let b = ProfileVertex {
                u: r * theta.cos(),
                v: r * theta.sin(),
                bulge: 0.0,
            };
            let got = profile_chord_error(&[a, b], false) - MARGIN;
            let n = ((theta / 10f64.to_radians()).ceil()).clamp(4.0, 72.0);
            let want = f::chord_sagitta(r, theta / n).unwrap_or(f64::NAN);
            w.see(rel(got, want), || {
                format!("r={r:.2}, theta={:.2} deg, n={n}", theta.to_degrees())
            });
        }
    }
    vec![Row { formula: "chord-sagitta", camcraft_fn: "geometry::profile_mesh::profile_chord_error", cases: w.cases,
               max_rel: w.max_rel, worst: w.at,
               note: "compared after removing CamCraft's fixed 1e-6 mm margin; radius recovered from the bulge".into() }]
}

fn speed_feed() -> Vec<Row> {
    let (mut n1, mut n2, mut vf) = (Worst::default(), Worst::default(), Worst::default());
    for vc in sweep(5.0, 1200.0, 40) {
        for d in sweep(0.2, 160.0, 40) {
            let want = f::spindle_speed(vc, d).unwrap_or(f64::NAN);
            n1.see(rel(rpm_for(vc, d), want), || {
                format!("Vc={vc:.1}, D={d:.2}")
            });
            n2.see(rel(rpm_at(vc, d).unwrap_or(f64::NAN), want), || {
                format!("Vc={vc:.1}, D={d:.2}")
            });
        }
    }
    for fz in sweep(0.001, 0.5, 20) {
        for z in 1..=12u32 {
            for n in sweep(100.0, 40_000.0, 20) {
                let want = f::table_feed(fz, z, n).unwrap_or(f64::NAN);
                vf.see(rel(feed_for(fz, z, n), want), || {
                    format!("fz={fz:.3}, z={z}, n={n:.0}")
                });
            }
        }
    }
    vec![
        Row {
            formula: "spindle-speed-feed (n)",
            camcraft_fn: "tools::cutting::rpm_for",
            cases: n1.cases,
            max_rel: n1.max_rel,
            worst: n1.at,
            note: String::new(),
        },
        Row {
            formula: "spindle-speed-feed (n)",
            camcraft_fn: "tools::turning_data::rpm_at",
            cases: n2.cases,
            max_rel: n2.max_rel,
            worst: n2.at,
            note: String::new(),
        },
        Row {
            formula: "spindle-speed-feed (vf)",
            camcraft_fn: "tools::cutting::feed_for",
            cases: vf.cases,
            max_rel: vf.max_rel,
            worst: vf.at,
            note: String::new(),
        },
    ]
}

#[test]
fn camcraft_against_formulas() {
    let groups = [
        scallop(),
        engagement(),
        mean_chip_rows(),
        chord(),
        speed_feed(),
    ];
    let rows: Vec<Row> = groups.iter().flatten().cloned().collect();
    println!("\n{}", table(&rows, AGREE));
    let agreeing = groups
        .iter()
        .filter(|g| g.iter().all(|r| r.agrees(AGREE)))
        .count();
    println!("formulas agreeing: {agreeing}/{}", groups.len());
    // Each difference as a finding in the shared form (CamCraftLabs#34). The harness
    // reports; it fails only when a comparison could not be made at all.
    let comparisons: Vec<_> = rows.iter().map(Row::comparison).collect();
    let list = formulas::check::findings(&comparisons, AGREE)
        .unwrap_or_else(|e| panic!("a comparison could not be made: {e}"));
    for f in &list {
        println!("{}", findings::render_text(f));
    }
    if let Ok(path) = std::env::var("FORMULA_FINDINGS_JSON") {
        let json = findings::Report::new(list).to_json().expect("findings json");
        std::fs::write(&path, json).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
