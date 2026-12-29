//! The finding of a deep and narrow pocket or slot names the walls of the slot as well as its
//! floor (CamCraftLabs#1563): the place line says `floor face <f> and walls [..]`, and the mark
//! carries the floor first and then the walls, so a person sees the place without changing the
//! Visual Style. The part is the deep slot of the window test: a straight slot with round corners,
//! two plane walls across it and two closed ends along it.
//! Provenance: our own tests and our own test parts.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::dot;
use machinability::{Analysis, Settings, analyze_with_brep};

fn rated(part: &str) -> (Brep, Analysis) {
    let file = data(&format!("{part}.brep.json"));
    analyze_with_brep(&file, &Settings::default()).unwrap_or_else(|e| panic!("{part}: {e}"))
}

#[test]
fn the_deep_narrow_finding_names_the_floor_and_the_walls() {
    let (b, a) = rated("parts/deep_slot");
    let found: Vec<usize> = a
        .report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.rule_id == "MACH-DEEP-NARROW")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(found.len(), 1, "one deep and narrow finding");
    let n = found[0];
    let f = &a.report.findings[n];
    let m = &a.marks[n];
    assert_eq!(m.rule_id, f.rule_id);

    // The mark carries the floor and the two walls of the slot: three faces, all of the part.
    assert_eq!(m.faces.len(), 3, "the floor and its two walls");
    assert_ne!(m.faces[0], m.faces[1]);
    assert_ne!(m.faces[0], m.faces[2]);
    assert_ne!(m.faces[1], m.faces[2]);
    let faces: Vec<_> = m
        .faces
        .iter()
        .map(|k| b.faces.get(*k).unwrap_or_else(|| panic!("face {k}")))
        .collect();
    let (floor, walls) = faces.split_first().expect("the floor and the walls");

    // The first face is the floor: it faces up, out of the pocket.
    assert!(
        dot(floor.normal, [0.0, 0.0, 1.0]) > 0.9999,
        "the floor faces up, not {:?}",
        floor.normal
    );
    // The other two are the walls: they stand square to the floor and face each other across the
    // slot (the closed ends of this slot run along X, the walls across Y).
    for w in walls {
        assert_eq!(w.kind, "plane", "a wall of the slot is a plane");
        assert!(
            dot(w.normal, [0.0, 0.0, 1.0]).abs() < 0.01,
            "a wall stands up, not {:?}",
            w.normal
        );
        assert!(
            dot(w.normal, [0.0, 1.0, 0.0]).abs() > 0.999,
            "the walls are across the slot, not {:?}",
            w.normal
        );
    }
    assert!(
        dot(walls[0].normal, walls[1].normal) < -0.999,
        "the two walls face each other"
    );

    // The finding still speaks of its floor, and the place names the floor and the walls, as the
    // place of MACH-SLOT-DEPTH does.
    let floor_id = m.faces[0];
    assert!(
        f.what.contains(&format!("floor (face {floor_id})")),
        "{}",
        f.what
    );
    let want = format!(
        "floor face {floor_id} and walls [{}]",
        m.faces[1..]
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert_eq!(f.location.detail.as_deref(), Some(want.as_str()));
}
