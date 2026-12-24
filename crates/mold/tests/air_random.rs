//! The trapped air of random blocks (CamCraftLabs#961) against an exact second method: the space
//! is cut into the 1 mm cubes that the block is made of, and the height at which the air of each
//! cube gets out is relaxed from the outside until nothing changes. No grid lines, no mesh.
//! Provenance: our own test, on made-up parts.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use mold::air::{AirSettings, air};

const SIZE: [usize; 3] = [40, 20, 16];

/// The trapped air in mm3 where `liquid` tells the cubes that the pour fills and `open` those
/// whose air is free. Cubes run from -1 to the size, so there is a layer of free space round.
fn exact(liquid: &dyn Fn([usize; 3]) -> bool, open: &dyn Fn([usize; 3]) -> bool) -> f64 {
    let n = SIZE.map(|s| s + 2);
    let id = |c: [usize; 3]| (c[0] * n[1] + c[1]) * n[2] + c[2];
    let mut out = vec![-1.0f64; n[0] * n[1] * n[2]];
    let mut stack = Vec::new();
    let mut all = Vec::new();
    for x in 0..n[0] {
        for y in 0..n[1] {
            for z in 0..n[2] {
                let c = [x, y, z];
                if liquid(c) {
                    all.push(c);
                    if open(c) {
                        out[id(c)] = (z + 1) as f64;
                        stack.push(c);
                    }
                }
            }
        }
    }
    while let Some(c) = stack.pop() {
        for k in 0..3 {
            for d in [-1i64, 1] {
                let m = c[k] as i64 + d;
                if m < 0 || m as usize >= n[k] {
                    continue;
                }
                let mut o = c;
                o[k] = m as usize;
                if !liquid(o) {
                    continue;
                }
                // Side by side the two meet up to their top; one over the other, at the seam.
                let seam = if k == 2 { c[2].max(o[2]) } else { c[2] + 1 } as f64;
                let through = out[id(c)].min(seam);
                if through > out[id(o)] {
                    out[id(o)] = through;
                    stack.push(o);
                }
            }
        }
    }
    let air = |c: &[usize; 3]| {
        let way = out[id(*c)];
        // Below zero: no way out at all, which is closed space and no pocket.
        if way < 0.0 {
            0.0
        } else {
            ((c[2] + 1) as f64 - way).clamp(0.0, 1.0)
        }
    };
    all.iter().map(air).sum()
}

#[test]
fn random_blocks_hold_the_air_of_the_exact_count() {
    let mut seed = 961u64;
    let mut roll = |n: usize| {
        // The numbers of Knuth's MMIX generator.
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let parts = std::env::var("AIR_PARTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let rules = mold::rules::rules().expect("rules");
    let (mut with_silicone, mut with_fill) = (0, 0);
    for part in 0..parts {
        // Many cuts leave mounds that end below the top, for the filling.
        let many = if part % 2 == 0 { 4 } else { 24 };
        let cuts: Vec<(P, P)> = (0..many + roll(6))
            .map(|_| {
                let (mut a, mut b) = ([0.0; 3], [0.0; 3]);
                for k in 0..3 {
                    let from = roll(SIZE[k] + 3) as i64 - 3;
                    let to = from + 2 + roll(SIZE[k] / 2) as i64;
                    a[k] = from.max(0) as f64;
                    b[k] = to.clamp(1, SIZE[k] as i64) as f64;
                }
                (a, b)
            })
            .filter(|(a, b)| (0..3).all(|k| a[k] < b[k]))
            .collect();
        let full = |c: [usize; 3]| {
            let mid = c.map(|x| x as f64 - 0.5);
            (0..3).all(|k| c[k] >= 1 && c[k] <= SIZE[k])
                && !cuts
                    .iter()
                    .any(|(a, b)| (0..3).all(|k| mid[k] > a[k] && mid[k] < b[k]))
        };
        let b = cut_box(SIZE.map(|s| s as f64), &cuts);
        let s = AirSettings {
            fill_up: Some(UP),
            ..AirSettings::default()
        };
        let got = air(&rules, &b, &s).unwrap_or_else(|e| panic!("{part}: {e}"));
        let border = |c: [usize; 3]| (0..3).any(|k| c[k] == 0 || c[k] == SIZE[k] + 1);
        let silicone = exact(&|c| !full(c), &border) / 1000.0;
        let top = (1..=SIZE[2])
            .rev()
            .find(|z| (1..=SIZE[0]).any(|x| (1..=SIZE[1]).any(|y| full([x, y, *z]))));
        let fill = exact(&full, &|c| Some(c[2]) == top) / 1000.0;
        for (name, pour, want) in [
            ("silicone", &got.silicone, silicone),
            ("fill", &got.fill, fill),
        ] {
            let sum: f64 = pour.pockets.iter().map(|p| p.volume_cm3).sum();
            assert!(
                (sum - want).abs() < 0.01 * want + 1e-6,
                "part {part}, {name}: {sum} cm3, not {want}; cuts {cuts:?}; {pour:?}"
            );
        }
        with_silicone += usize::from(silicone > 0.0);
        with_fill += usize::from(fill > 0.0);
    }
    assert!(
        with_silicone * 4 > parts && with_fill > 0,
        "{with_silicone} {with_fill}"
    );
}
