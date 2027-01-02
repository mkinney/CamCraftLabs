//! The Buster Beagle MK4, and the clamp and mold size of the MK3 and MK4 with the maker's pneumatic
//! vise kit (CamCraftLabs#1675), on solid blocks and the cup of tests/shapes.
//!
//! Hand values (1 in2 = 645.16 mm2; 1 in3 = 16387.064 mm3):
//! - 3 in3 = 49161.192 mm3 and 5 in3 = 81935.32 mm3; the shot range is 20-80 % (processes.json).
//! - The vise kit: 2 US tons = 1.814 t, held as 1.8 t; 160 x 145 x 195 mm for both halves.
//! - PP needs 2-3 t/in2 (materials.json); the upper end is the requirement.
//!
//! Provenance: our own tests; the limits are the sourced rows of data/mold/machines/.

mod shapes;

use findings::Severity;
use mold::data::{Value, check_table, machines};
use mold::fit::{Feed, Fit, Job, Tables, check};
use mold::mesh::Tri;
use shapes::{cuboid, cup};

const KITS: [&str; 2] = ["buster-beagle-mk3-vise-kit", "buster-beagle-mk4-vise-kit"];
const PLAIN: [&str; 3] = [
    "buster-beagle-mk3",
    "buster-beagle-mk4",
    "buster-beagle-mk4-extension",
];
/// A mold that the kit's vise takes, turned in any way.
const BLOCK: [f64; 3] = [100.0, 80.0, 60.0];

fn run(part: &[Tri], machine: &str, feed_mm3: f64, block: [f64; 3]) -> Fit {
    let job = Job {
        process: "injection".into(),
        material: "pp".into(),
        machine: machine.into(),
        pull: [0.0, 0.0, 1.0],
        cavities: 1,
        feed: Feed {
            volume_mm3: feed_mm3,
            projected_mm2: 0.0,
        },
        block_mm: Some(block),
        flow: None,
    };
    check(part, &job, &Tables::shipped().expect("tables")).expect("fit")
}

/// A solid block `x` x `y` on the parting plane and `z` along the pull.
fn solid(x: f64, y: f64, z: f64) -> Vec<Tri> {
    cuboid([0.0; 3], [x, y, z])
}

fn ids(fit: &Fit) -> Vec<(&str, Severity)> {
    fit.findings
        .iter()
        .map(|f| (f.rule_id.as_str(), f.severity))
        .collect()
}

#[test]
fn the_records_have_their_sources_and_the_kit_its_condition() {
    let table = machines().expect("machine files parse");
    let rules = mold::rules::rules().expect("rules");
    assert!(check_table("machines", &table, &rules).is_empty());
    let value = |id: &str, key: &str| -> &Value { &table.rows[id].values[key] };
    for (id, shot, src) in [
        ("buster-beagle-mk4", 3.0, "w-buster-beagle-mk4"),
        ("buster-beagle-mk4-vise-kit", 3.0, "w-buster-beagle-mk4"),
        (
            "buster-beagle-mk4-extension",
            5.0,
            "w-buster-beagle-mk4-extension",
        ),
    ] {
        let v = value(id, "shot");
        assert_eq!(
            (v.max, v.unit.as_deref()),
            (Some(shot), Some("in3")),
            "{id}"
        );
        assert_eq!(v.src.as_deref(), Some(src), "{id}");
        // The second shop gives the same shot.
        assert_eq!(value(id, "shot_web").max, Some(shot), "{id}");
    }
    let stroke = value("buster-beagle-mk4-extension", "shot").text.as_deref();
    assert!(stroke.is_some_and(|t| t.contains("300 mm stroke")));
    for id in KITS {
        assert!(table.rows[id].name.ends_with("with the pneumatic vise kit"));
        let clamp = value(id, "clamp");
        let text = clamp.text.as_deref().unwrap_or_default();
        for words in [
            "about 2 tons",
            "only with the pneumatic vise kit",
            "American ton",
        ] {
            assert!(text.contains(words), "{id}: {text}");
        }
        // 2 US tons of 32000 oz each, in t, not rounded up (the exact ounce of presses.py).
        let us = 2.0 * 32_000.0 * 28.349523125 / 1e6;
        let max = clamp.max.expect("a force");
        assert!(max <= us && us - max < 0.1, "{id}: {max} t, {us} t");
        let room = ["mold_box_a", "mold_box_b", "mold_box_c"].map(|k| value(id, k).max);
        assert_eq!(room, [Some(160.0), Some(145.0), Some(195.0)], "{id}");
        let text = value(id, "mold_box_a").text.as_deref().unwrap_or_default();
        assert!(text.contains("only with the pneumatic vise kit"), "{text}");
        assert!(text.contains("both mold halves together"), "{text}");
    }
}

#[test]
fn with_a_plain_vise_the_clamp_and_the_mold_size_stay_not_known() {
    let table = machines().expect("machines");
    for id in PLAIN {
        for key in ["clamp", "mold_envelope"] {
            let v = &table.rows[id].values[key];
            assert!(!v.checked && v.open.is_some(), "{id} {key}");
        }
        assert!(!table.rows[id].values.contains_key("mold_box_a"), "{id}");
        // 24000 mm3: 48.8 % of 3 in3 and 29.3 % of 5 in3, so only the two notes are left, also for
        // a mold that no vise of the data takes.
        let fit = run(&solid(20.0, 30.0, 40.0), id, 0.0, [500.0; 3]);
        assert_eq!(
            ids(&fit),
            [
                ("MOLD-CLAMP", Severity::Note),
                ("MOLD-SIZE", Severity::Note)
            ],
            "{id}"
        );
    }
}

#[test]
fn the_build_plan_gives_no_seat_and_no_pressure() {
    let table = machines().expect("machines");
    for id in PLAIN.iter().chain(&KITS) {
        for key in ["sprue_seat", "injection_pressure"] {
            let v = &table.rows[*id].values[key];
            assert!(!v.checked && v.open.is_some(), "{id} {key}");
        }
        assert!(!mold::make_feed::has_seat(&table.rows[*id]), "{id}");
    }
}

#[test]
fn a_part_that_fits_the_kit_has_no_finding() {
    // 300 mm2 = 0.465 in2, x 3 t/in2 = 1.395 t; 12000 mm3 = 24.4 % of 3 in3.
    for id in KITS {
        let fit = run(&solid(15.0, 20.0, 40.0), id, 0.0, BLOCK);
        assert_eq!(ids(&fit), [], "{id}");
        assert!((fit.shot_fraction.expect("share") - 0.244095).abs() < 1e-5);
        assert!((fit.clamp_needed_t.expect("clamp").1 - 1.395).abs() < 1e-3);
    }
}

#[test]
fn a_shot_too_large_for_the_mk4_fits_it_with_the_extension() {
    // 42000 mm3 = 85.4 % of 3 in3, above 80 %, and 51.3 % of 5 in3.
    let part = solid(15.0, 20.0, 140.0);
    for id in KITS {
        let fit = run(&part, id, 0.0, BLOCK);
        assert_eq!(ids(&fit), [("MOLD-SHOT", Severity::WillFail)], "{id}");
        assert!(fit.shot_over);
    }
    let long = run(&part, "buster-beagle-mk4-extension", 0.0, BLOCK);
    assert!(!long.shot_over && !long.shot_under);
    assert!((long.shot_fraction.expect("share") - 0.512599).abs() < 1e-5);
}

#[test]
fn a_mold_too_large_for_the_kit_is_found() {
    let part = solid(15.0, 20.0, 40.0);
    for id in KITS {
        // The whole room fits, turned too; 1 mm more on the longest side does not.
        assert_eq!(ids(&run(&part, id, 0.0, [195.0, 160.0, 145.0])), [], "{id}");
        for block in [[196.0, 100.0, 60.0], [150.0, 150.0, 150.0]] {
            let fit = run(&part, id, 0.0, block);
            assert_eq!(ids(&fit), [("MOLD-SIZE", Severity::WillFail)], "{id}");
        }
    }
}

#[test]
fn a_clamp_too_small_is_found_by_the_smaller_ton() {
    for id in KITS {
        // The cup: 1200 mm2 = 1.86 in2, x 3 t/in2 = 5.58 t; with 3000 mm3 of feed 20.7 % of 3 in3.
        let fit = run(&cup(), id, 3000.0, BLOCK);
        assert_eq!(ids(&fit), [("MOLD-CLAMP", Severity::WillFail)], "{id}");
        assert_eq!(fit.findings[0].why.limit.as_deref(), Some("1.8 t"));
        // 400 mm2 = 0.62 in2, x 3 t/in2 = 1.86 t: above 2 US tons, below 2 t.
        let fit = run(&solid(20.0, 20.0, 30.0), id, 0.0, BLOCK);
        assert_eq!(ids(&fit), [("MOLD-CLAMP", Severity::WillFail)], "{id}");
    }
}
