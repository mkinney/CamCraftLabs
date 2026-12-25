//! A flat top with a very dense mesh takes seconds (CamCraftLabs#1218).
//! Provenance: our own test part, the one of the issue.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, air};
use std::time::{Duration, Instant};

/// A box 100 x 100 x 10 mm whose top and bottom are cut into n x n squares by boxes without width:
/// they remove nothing, so each face stays one flat plateau.
fn dense(n: usize) -> Brep {
    let size: P = [100.0, 100.0, 10.0];
    let at = |i: usize| 100.0 * i as f64 / n as f64;
    let along_x = (1..n).map(|i| ([at(i), 0.0, 0.0], [at(i), 100.0, 10.0]));
    let along_y = (1..n).map(|i| ([0.0, at(i), 0.0], [100.0, at(i), 10.0]));
    cut_box(size, &along_x.chain(along_y).collect::<Vec<_>>())
}

fn check(b: &Brep) -> (Air, Duration) {
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some(UP),
        ..AirSettings::default()
    };
    let rules = mold::rules::rules().expect("rules");
    let start = Instant::now();
    let a = air(&rules, b, &s).expect("a closed part");
    (a, start.elapsed())
}

#[test]
fn a_dense_flat_top_holds_no_air_and_is_quick() {
    let b = dense(200);
    let tris: usize = b.faces.iter().map(|f| f.triangles.len()).sum();
    assert!(tris > 160_000, "only {tris} triangles");
    let (a, took) = check(&b);
    for p in [&a.silicone, &a.fill] {
        assert!(p.pockets.is_empty() && p.small.is_empty(), "{p:?}");
    }
    println!("{tris} triangles: {took:?}");
    assert!(took.as_secs_f64() < 10.0, "{took:?} for {tris} triangles");
}
