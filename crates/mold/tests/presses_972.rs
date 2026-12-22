//! Provenance: designer FAQ shot capacities; our own synthetic cup and fit calculations.
mod shapes;

use mold::data::{check_table, machines};
use mold::fit::{Feed, Job, Tables, check};

#[test]
fn press_catalog_preserves_sources_and_unknown_limits() {
    let table = machines().expect("machine files parse");
    assert!(check_table("machines", &table, &mold::rules::rules().expect("rules")).is_empty());
    for id in [
        "emco-999",
        "buster-beagle-mk1",
        "buster-beagle-mk2",
        "buster-beagle-mk3",
    ] {
        let row = &table.rows[id];
        for key in ["clamp", "mold_envelope", "injection_pressure", "sprue_seat"] {
            assert!(!row.values[key].checked);
            assert!(row.values[key].open.is_some());
        }
    }
    assert!(!table.rows["emco-999"].values["shot"].checked);
}

#[test]
fn maker_shot_capacities_drive_overfill_and_unknown_stays_unknown() {
    let tables = Tables::shipped().expect("tables");
    for (id, capacity) in [
        ("buster-beagle-mk1", Some(1.3)),
        ("buster-beagle-mk2", Some(2.0)),
        ("buster-beagle-mk3", Some(3.0)),
        ("emco-999", None),
    ] {
        let job = Job {
            process: "injection".into(),
            material: "pp".into(),
            machine: id.into(),
            pull: [0.0, 0.0, 1.0],
            cavities: 10,
            feed: Feed {
                volume_mm3: 3000.0,
                projected_mm2: 150.0,
            },
            block_mm: None,
            flow: None,
        };
        let fit = check(&shapes::cup(), &job, &tables).expect("fit");
        if let Some(cap) = capacity {
            assert!((fit.shot_capacity_mm3.expect("capacity") - cap * 16387.064).abs() < 1e-6);
            assert!(fit.shot_over);
            assert!(fit.findings.iter().any(|f| f.rule_id == "MOLD-SHOT"));
        } else {
            assert_eq!(fit.shot_capacity_mm3, None);
            assert!(!fit.notes.is_empty());
        }
    }
}
