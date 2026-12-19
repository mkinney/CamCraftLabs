//! Provenance: own end-to-end STEP reader regression for CamCraftLabs#627.

#[test]
fn the_page_reads_the_plate_and_returns_the_floor_card_and_all_marked_faces() {
    let step = include_bytes!("../../../data/mold/test-parts/floor_note.step");
    let out: serde_json::Value = serde_json::from_str(&moldability_web::check_json(
        "plate.step",
        step,
        r#"{"material":"pp"}"#,
    ))
    .expect("reply");
    assert_eq!(out["ok"], true, "{out}");
    let index = out["check"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .position(|f| f["rule_id"] == "MOLD-HOLE-FLOOR")
        .expect("floor");
    let f = &out["check"]["report"]["findings"][index];
    assert_eq!(f["severity"], "note");
    assert!(
        f["what"]
            .as_str()
            .expect("what")
            .contains("nominal wall 5.00 mm")
    );
    assert!(
        out["cards"][index]["sketch"]
            .as_str()
            .expect("sketch")
            .contains("Blind hole")
    );
    assert!(
        out["check"]["marks"][index]["faces"]
            .as_array()
            .expect("faces")
            .len()
            >= 3
    );
}
