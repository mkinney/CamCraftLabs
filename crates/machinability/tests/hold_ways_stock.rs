//! The plan's line and the advice give one answer to "does the raw stock hold this setup"
//! (CamCraftLabs#1264), on every stored B-rep part of `data/`, from the nine sets of sides of the
//! issue, with and without the stock faces cut, for vises of 60 and 101.6 mm:
//!
//! 1. the advice offers `raw_stock` exactly when the plan says `stock`;
//! 2. a `wide_stock` hold names an opening wider than the vise, and gets no `raw_stock`, as a
//!    `wide_vise` hold gets no `vise`;
//! 3. the seeded cases of MACH-HOLD still fire (`hold.rs`), and a setup the stock holds is never
//!    `Hold::None`, so it gets no MACH-HOLD.
//!
//! Provenance: our own tests; the geometry is `src/stockhold.rs`, which both sides ask.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::plan::{Hold, hold_text};
use machinability::settings::six_axes;
use machinability::{Settings, access, analyze, holdways, plan, reader};

/// The nine sets of sides of CamCraftLabs#1264: top; top and bottom; +x; both x; both y; the four
/// sides; the six sides, also in reverse and with the sides first.
const SETS: [&[usize]; 9] = [
    &[0],
    &[0, 1],
    &[2],
    &[2, 3],
    &[4, 5],
    &[2, 3, 4, 5],
    &[0, 1, 2, 3, 4, 5],
    &[5, 4, 3, 2, 1, 0],
    &[2, 3, 4, 5, 0, 1],
];

const VISES: [f64; 2] = [60.0, 101.6];

/// Every stored B-rep part of `data/`, in every directory, by its path under `data/`.
fn stored() -> Vec<(String, Brep)> {
    let root = format!("{}/../../data", env!("CARGO_MANIFEST_DIR"));
    let mut paths: Vec<_> = std::fs::read_dir(&root)
        .expect("the data")
        .filter_map(|e| e.ok())
        .flat_map(|e| walk(&e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".brep.json"))
        .collect();
    paths.sort();
    assert!(paths.len() > 150, "{}", paths.len());
    let load = |p: &std::path::PathBuf| {
        let p = p.to_string_lossy().to_string();
        let name = p
            .strip_prefix(&root)
            .unwrap_or(&p)
            .trim_start_matches('/')
            .to_string();
        (name, reader::load(&p).expect("load"))
    };
    paths.iter().map(load).collect()
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn the_plan_and_the_advice_give_one_answer_about_the_stock() {
    let parts = stored();
    std::thread::scope(|scope| {
        for chunk in parts.chunks(parts.len().div_ceil(6)) {
            scope.spawn(move || {
                for (name, brep) in chunk {
                    let mesh = Mesh::from_brep(brep);
                    let six = Settings {
                        directions: six_axes(),
                        ..Settings::default()
                    };
                    let acc = access::compute(brep, &mesh, &six);
                    for set in SETS {
                        for machine_stock_faces in [false, true] {
                            for vise_width in VISES {
                                let s = Settings {
                                    machine_stock_faces,
                                    vise_width,
                                    ..six.clone()
                                };
                                let setups = plan::plan(brep, &mesh, &acc, set, &s);
                                let all =
                                    holdways::advices(brep, &mesh, &setups, &s).expect("advices");
                                for (p, ways) in setups.iter().zip(&all) {
                                    let what = format!(
                                        "{name} {} of {set:?} stock={machine_stock_faces} \
                                         vise={vise_width} {} ({:?})",
                                        set.len(),
                                        p.side,
                                        p.hold
                                    );
                                    let stock = ways.iter().any(|w| w.id == "raw_stock");
                                    match &p.hold {
                                        Hold::Stock => assert!(
                                            stock,
                                            "{what}: the plan says the stock holds, the advice \
                                             does not say raw_stock: {ways:?}"
                                        ),
                                        Hold::WideStock { gap } => {
                                            assert!(
                                                !stock,
                                                "{what}: raw_stock is offered although the vise \
                                                 is too narrow: {ways:?}"
                                            );
                                            assert!(
                                                *gap > vise_width,
                                                "{what}: the opening {gap} fits the vise"
                                            );
                                        }
                                        _ => assert!(
                                            !stock,
                                            "{what}: the advice says raw_stock although the plan \
                                             holds the setup another way: {ways:?}"
                                        ),
                                    }
                                }
                            }
                        }
                    }
                }
            });
        }
    });
}

/// The stock on the sides the plane faces of the plan do not reach: the outline of the mesh finds
/// it, and the plan says so too (CamCraftLabs#1264). `no_clamp` from the two x sides: the right
/// setup had no hold and a false MACH-HOLD while the advice said the raw stock holds it.
#[test]
fn the_stock_on_sides_the_plane_faces_do_not_reach_holds_too() {
    let b = reader::load(&data("parts/no_clamp.brep.json")).expect("load");
    let s = Settings {
        directions: vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],
        ..Settings::default()
    };
    let a = analyze("no_clamp", &b, &s).expect("analyze");
    let right = a
        .setup_plan
        .iter()
        .position(|p| p.side == "right")
        .expect("the right setup");
    assert_eq!(
        a.setup_plan[right].hold,
        Hold::Stock,
        "{}",
        a.setup_plan_text
    );
    assert!(
        a.hold_ways[right].iter().any(|w| w.id == "raw_stock"),
        "{:?}",
        a.hold_ways[right]
    );
    // The false MACH-HOLD of the right setup is gone; the other side may still have one of its
    // own (this part has no clamp pair from there).
    let holds: Vec<&str> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-HOLD")
        .map(|f| f.what.as_str())
        .collect();
    assert!(
        !holds.iter().any(|w| w.contains("the right setup")),
        "{holds:?}"
    );
}

/// The stock wider than the vise: the line says how far a vise must open, as a pair that wide is
/// `wide_vise`, the advice offers no `raw_stock` for this vise, and MACH-HOLD does not fire
/// (CamCraftLabs#1264). `bottle-shape` from the six sides in reverse, stock faces cut: the stock
/// is 72 mm apart and the vise opens to 60 mm.
#[test]
fn stock_wider_than_the_vise_names_the_opening_and_holds_with_a_larger_one() {
    let b = reader::load(&data("../mold/examples/bottle-shape.brep.json")).expect("load");
    let mesh = Mesh::from_brep(&b);
    let s = Settings {
        directions: six_axes(),
        machine_stock_faces: true,
        vise_width: 60.0,
        ..Settings::default()
    };
    let acc = access::compute(&b, &mesh, &s);
    let setups = plan::plan(&b, &mesh, &acc, &[5, 4, 3, 2, 1, 0], &s);
    let front = &setups[0];
    let Hold::WideStock { gap } = front.hold else {
        panic!("{:?}", front.hold);
    };
    assert!((gap - 72.0).abs() < 0.1, "{gap}");
    let line = hold_text(&front.hold);
    assert!(line.contains("opens to 72.0 mm"), "{line}");
    let ways = holdways::advices(&b, &mesh, &setups, &s).expect("advices");
    assert!(
        !ways[0].iter().any(|w| w.id == "raw_stock"),
        "{:?}",
        ways[0]
    );
}
