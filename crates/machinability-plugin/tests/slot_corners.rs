//! The four corners of one slot of the slot plate, one at a time (CamCraftLabs#310, the owner's
//! comment: only the 2 corners at one end of a slot could be rounded). Natively: each of the four
//! is a finding of its own, its plan is one `solid.fillet` on its own corner edge, and its walls
//! have room for the fillet. The same four clicks run through SolidCraft in CI
//! (sequence-tests/four-corners-one-slot.json, whose points are printed here).

use machinability::Settings;
use machinability::fix::Pick;
use machinability::geom::{len, sub};
use machinability_plugin::fix;
use serde_json::json;

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// As tests/fix.rs: a 1 mm tool (so R1.3) and the six sides.
fn made_with() -> Settings {
    Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

/// The points of the corners of the slot of `first`: the corners nearest to it, it included.
fn one_slot(all: &[machinability::fix::Target], first: usize) -> Vec<machinability::fix::Target> {
    let at = all[first].at;
    let mut near: Vec<_> = all.to_vec();
    near.sort_by(|a, b| len(sub(a.at, at)).total_cmp(&len(sub(b.at, at))));
    near.truncate(4);
    near
}

/// The rate reply gives each finding's point, the corner edge's midpoint the fix fillets, so a
/// caller (the CI sequences) can click a given corner's row.
#[test]
fn the_rate_reply_gives_each_finding_its_point() {
    let s = made_with();
    let r = machinability_plugin::rate(
        &read("solidcraft/slot_plate.step"),
        &s,
        &["Body1".into()],
        &[],
    )
    .unwrap();
    let findings = r.reply["findings"].as_array().unwrap();
    assert_eq!(findings.len(), r.analysis.marks.len());
    for (f, m) in findings.iter().zip(&r.analysis.marks) {
        assert_eq!(f["at"], json!(m.at), "{f}");
    }
    // The four corners of the slot at x -52..-48, y -31..-19, as the CI sequence clicks them.
    for at in [
        [-52.0, -19.0, 2.0],
        [-48.0, -19.0, 2.0],
        [-52.0, -31.0, 2.0],
        [-48.0, -31.0, 2.0],
    ] {
        let hit = findings
            .iter()
            .filter(|f| f["rule_id"] == "MACH-SHARP-CORNER" && f["at"] == json!(at))
            .count();
        assert_eq!(hit, 1, "{at:?}");
    }
}

#[test]
fn each_corner_of_one_slot_is_planned_alone_on_its_own_edge() {
    let s = made_with();
    let step = read("solidcraft/slot_plate.step");
    let r = fix::radius(&json!({}), &s).unwrap();
    let all = fix::plan(&step, &s, &Pick::All, r).unwrap();
    assert_eq!(all.targets.len(), 72);
    let slot = one_slot(&all.targets, 0);
    // A slot is a rectangle: its 4 corner edges are 2 at each end, so two x and two y values.
    let mut xs: Vec<f64> = slot.iter().map(|t| t.at[0]).collect();
    let mut ys: Vec<f64> = slot.iter().map(|t| t.at[1]).collect();
    xs.sort_by(f64::total_cmp);
    ys.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    assert_eq!((xs.len(), ys.len()), (2, 2), "not one slot: {xs:?} {ys:?}");
    for t in &slot {
        println!(
            "slot corner: finding {} at [{}, {}, {}]",
            t.number, t.at[0], t.at[1], t.at[2]
        );
        let one = fix::plan(&step, &s, &Pick::Numbers(vec![t.number]), r).unwrap();
        assert_eq!(one.targets.len(), 1);
        assert_eq!(
            fix::fillet(&one.targets, r, "Part")["edges"],
            json!([[t.at[0], t.at[1], t.at[2]]]),
            "finding {}",
            t.number
        );
        assert_eq!(
            fix::room(&one.brep, &one.targets, r),
            vec![],
            "finding {}",
            t.number
        );
    }
}
