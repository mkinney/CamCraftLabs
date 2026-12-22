//! Gravity casting (CamCraftLabs#235): the ingates enter the part's -X side and are not cut
//! over its top, and the pour that CAST-MELT checks counts the full basin.

mod make_common;

use findings::Severity;
use machinability::geom::{V, add, scale, sub};
use mold::make::{Made, MakeSettings, make};
use mold::make_checks::{inside, tris};
use mold::settings::Settings;
use mold::shape::Shape;

const GRAVITY: [(&str, &str); 2] = [
    ("gravity-permanent", "aluminium-a356"),
    ("zamak-gravity", "zamak-3"),
];

fn made(process: &str, metal: &str, crucible_cm3: Option<f64>) -> Made {
    let s = MakeSettings {
        cavities: 1,
        check: Settings {
            process: process.into(),
            material: metal.into(),
            ..Settings::default()
        },
        process: process.into(),
        mold_material: None,
        machine: String::new(),
        crucible: None,
        crucible_cm3,
        add_draft: false,
        shrink_pct: None,
        part_body: "thick".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    };
    make("thick.brep.json", &make_common::part("thick"), &s)
        .unwrap_or_else(|e| panic!("thick by {process}: {e}"))
}

fn boxes<'a>(m: &'a Made, piece: &'a str) -> impl Iterator<Item = (V, V)> + 'a {
    m.plan
        .cuts
        .iter()
        .filter(move |c| c.piece == piece)
        .map(move |c| match c.shape {
            Shape::Box { min, max } => (min, max),
            _ => panic!("{piece} is not a box"),
        })
}

#[test]
fn each_ingate_enters_the_parts_minus_x_side_and_lies_over_no_other_face() {
    // The thick part is a 2 mm plate with a boss on it. Its -X side is the plate's edge, at the
    // part's least X; an ingate cut over the plate's top would leave a slab of metal on it.
    let b = make_common::part("thick");
    let t = tris(&b);
    let (lo, _) = b.bbox();
    for (process, metal) in GRAVITY {
        let m = made(process, metal, None);
        let (o, k) = (m.plan.origin, m.plan.factor);
        let side_x = add(o, scale(sub(lo, o), k))[0];
        let mut n = 0;
        for (min, max) in boxes(&m, "Ingate") {
            n += 1;
            assert!(
                max[0] > side_x,
                "{process}: the ingate does not reach the part"
            );
            let mut met = false;
            for i in 0..=40 {
                for j in 0..=8 {
                    for l in 0..=8 {
                        let f = |a: usize, s: f64, kk: usize| {
                            min[kk] + (max[kk] - min[kk]) * a as f64 / s
                        };
                        let q = [f(i, 40.0, 0), f(j, 8.0, 1), f(l, 8.0, 2)];
                        // The point in the unscaled part's frame, a hair inside the box.
                        let u = add(o, scale(sub(q, o), 1.0 / k));
                        let u = [u[0], u[1], u[2].clamp(lo[2] + 1e-3, f64::MAX)];
                        if inside(&t, u) {
                            met = true;
                        } else {
                            assert!(
                                q[0] <= side_x + 0.6,
                                "{process}: ingate metal outside the part at {q:?}, past its -X side at X {side_x:.2}"
                            );
                        }
                    }
                }
            }
            assert!(met, "{process}: the ingate never meets the part");
        }
        assert!(n >= 1, "{process}: no ingate");
    }
}

#[test]
fn the_melt_counts_the_full_basin() {
    for (process, metal) in GRAVITY {
        let m = made(process, metal, None);
        let f = &m.plan.cast.as_ref().expect("cast plan").feed;
        let part_mm3 = make_common::part("thick").volume * m.plan.factor.powi(3);
        let top = m.plan.block_max[2];
        let (bmin, bmax) = boxes(&m, "Pouring basin").next().expect("basin");
        let basin = (bmax[0] - bmin[0]) * (bmax[1] - bmin[1]) * (top - bmin[2]);
        let without = part_mm3 + m.plan.feed_volume_mm3;
        assert!(
            (f.melt_mm3 - (without + basin)).abs() < 1e-6 * f.melt_mm3,
            "{process}: melt {} mm3, want casting and feed {without} plus basin {basin}",
            f.melt_mm3
        );
        // A crucible that holds the pour without the basin is too small for this mold.
        let cm3 = without * 1.01 / 1000.0;
        let small = made(process, metal, Some(cm3));
        let fails = small
            .report
            .findings
            .iter()
            .any(|x| x.rule_id == "CAST-MELT" && x.severity != Severity::Note);
        assert!(fails, "{process}: a {cm3:.1} cm3 crucible passes CAST-MELT");
        let note = m
            .report
            .findings
            .iter()
            .find(|x| x.rule_id == "CAST-MELT")
            .expect("CAST-MELT");
        assert!(note.what.contains("the full basin"), "{}", note.what);
    }
}
