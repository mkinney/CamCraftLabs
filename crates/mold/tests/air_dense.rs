//! A flat top cut into a dense mesh is measured by the grid's own columns, not by a crown per
//! triangle of the mesh (CamCraftLabs#1218).
//! Provenance: our own test part, as the audit of #1218 measured it.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use machinability::brep::Brep;
use mold::air::{AirSettings, air};
use std::time::Instant;

/// A 100 x 100 x 10 mm box whose top and bottom are cut into n x n squares: shallow grooves
/// along X and along Y on each face, so the face is a plateau of n x n cells.
fn dense(n: usize) -> Brep {
    let size: P = [100.0, 100.0, 10.0];
    let mut cuts = Vec::new();
    for i in 1..n {
        let at = 100.0 * i as f64 / n as f64;
        for (z0, z1) in [(9.5, 11.0), (-1.0, 0.5)] {
            cuts.push(([at - 0.1, -1.0, z0], [at + 0.1, 101.0, z1]));
            cuts.push(([-1.0, at - 0.1, z0], [101.0, at + 0.1, z1]));
        }
    }
    cut_box(size, &cuts)
}

fn check(b: &Brep) -> mold::air::Air {
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some(UP),
        ..AirSettings::default()
    };
    air(&mold::rules::rules().expect("rules"), b, &s).expect("a closed part")
}

#[test]
fn a_dense_flat_top_holds_no_air_and_is_quick() {
    let t = Instant::now();
    let b = dense(48);
    let tris: usize = b.faces.iter().map(|f| f.triangles.len()).sum();
    let a = check(&b);
    let elapsed = t.elapsed();
    // The audit measured 25.7 s for 158,400 triangles before the fix; this part is 73,724 and
    // the bound leaves room for a slow CI machine.
    assert!(tris > 50_000, "only {tris} triangles");
    assert!(
        a.silicone.pockets.is_empty() && a.fill.pockets.is_empty(),
        "{:?} / {:?}",
        a.silicone.pockets,
        a.fill.pockets
    );
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "{elapsed:?} for {tris} triangles"
    );
}
