//! One face that cannot be read does not take the rating of the part away (MACH-FACE-UNREAD,
//! CamCraftLabs#1630): the others are rated, and the report names the face and says that it is not
//! checked. What measures or changes a part still refuses it.
//! Provenance: our own tests and test geometry.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::brep::UNREAD;
use machinability::{Settings, analyze};
use machinability_web::{analyze_json, step};
use serde_json::Value;

const TOP: [f64; 4] = [20.0, 24.0, 20.0, 24.0];

/// The block whose top lies 3 mm off its own edges.
fn torn() -> String {
    stepgen::saddle_block(TOP, 3.0)
}

/// The block whose top is an offset of its patch, a kind of surface that the reader does not take.
fn offset() -> String {
    let text = stepgen::saddle_block(TOP, 0.0);
    let line = text.lines().find(|l| l.contains("B_SPLINE_SURFACE"));
    let (patch, _) = line.and_then(|l| l.split_once('=')).expect("patch");
    let face = format!(",{patch},.T.)");
    assert!(text.contains(&face));
    let other = format!("DATA;\n#9001=OFFSET_SURFACE('',{patch},0.0,.F.);");
    text.replace(&face, ",#9001,.T.)")
        .replacen("DATA;", &other, 1)
}

#[test]
fn the_other_faces_are_rated_and_the_report_names_the_one_that_is_not() {
    for (what, text) in [("torn", torn()), ("offset", offset())] {
        let b = step::read_to_rate(&text).expect(what);
        let kinds: Vec<&str> = b.faces.iter().map(|f| f.kind.as_str()).collect();
        assert_eq!(kinds, [UNREAD, "plane", "plane", "plane", "plane", "plane"]);
        assert!(b.volume > 40.0 * 30.0 * 20.0 && b.volume < 40.0 * 30.0 * 27.1);
        let a = analyze("block", &b, &Settings::default()).expect("analyze");
        let named = a.report.findings.iter().zip(&a.marks);
        let named: Vec<_> = named.filter(|(_, m)| m.faces.contains(&0)).collect();
        assert_eq!(named.len(), 1, "{what}: {:?}", a.report.findings);
        let (f, _) = named[0];
        assert_eq!(f.rule_id, "MACH-FACE-UNREAD");
        assert!(f.what.contains("not checked"), "{}", f.what);
        f.validate().expect("complete finding");
        // It is no fault of the part: the block of planes alone gets the same score.
        assert!(a.score > 95.0, "{what}: {}", a.score);
    }
}

#[test]
fn the_page_rates_it_too() {
    let v: Value = serde_json::from_str(&analyze_json("block.step", &torn(), "{}")).expect("json");
    assert!(v.get("error").is_none(), "{v}");
    assert!(v.to_string().contains("MACH-FACE-UNREAD"));
}

#[test]
fn what_measures_or_changes_a_part_refuses_it_and_names_the_face() {
    let e = step::read(&torn()).expect_err("torn");
    assert!(e.contains("face 0"), "{e}");
    let e = step::read(&offset()).expect_err("offset");
    assert!(e.to_lowercase().contains("offset"), "{e}");
}

#[test]
fn a_part_with_no_face_that_can_be_read_is_an_error() {
    let text = stepgen::domes(0, 20.0, 5.0, true);
    let only = text.replace("PLANE(", "OFFSET_SURFACE(");
    assert!(step::read_to_rate(&only).is_err());
}
