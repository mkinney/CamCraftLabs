//! The words of a silicone mold's notes (CamCraftLabs#236): the RESIN-BOX note names the low
//! point only when the gate is there, and a rating that is not in C or F gives no "0 C".

mod make_common;

use make_common::{part, silicone_settings};
use mold::data::parse_table;
use mold::fit::Tables;
use mold::silicone::{make, make_with};
use serde_json::Value;

fn resin_box(m: &mold::silicone::SiliconeMade) -> String {
    m.report
        .findings
        .iter()
        .find(|f| f.rule_id == "RESIN-BOX")
        .map(|f| f.what.clone())
        .unwrap_or_default()
}

#[test]
fn the_gate_is_called_the_low_point_only_when_the_parting_plane_is_at_the_bottom() {
    let mut s = silicone_settings("boss", "resin-silicone", "smooth-cast-300", "mold-star");
    let low = make("boss.brep.json", &part("boss"), &s).expect("default");
    assert!(
        resin_box(&low).contains("low point of the cavity"),
        "{}",
        resin_box(&low)
    );
    // Parting 1 mm above the boss plate's bottom: the gate is about 1 mm (times the shrink) up.
    let (lo, _) = part("boss").bbox();
    s.check.parting = Some(lo[2] + 1.0);
    let mid = make("boss.brep.json", &part("boss"), &s).expect("parting 1");
    let w = resin_box(&mid);
    assert!(!w.contains("low point"), "{w}");
    assert!(
        w.contains("the gate is 1.0 mm above the lowest point of the cavity"),
        "{w}"
    );
}

#[test]
fn a_silicone_rating_not_in_c_or_f_gives_no_zero_degree_note() {
    let s = silicone_settings("boss", "resin-silicone", "smooth-cast-300", "mold-star");
    let shipped = make("boss.brep.json", &part("boss"), &s).expect("shipped");
    assert!(
        shipped
            .plan
            .notes
            .iter()
            .any(|n| n.contains("is rated to 232 C"))
    );
    let mut mats: Value = serde_json::from_str(mold::MATERIALS_JSON).expect("json");
    mats["rows"]["mold-star"]["values"]["service"]["unit"] = "h".into();
    let t = Tables {
        materials: parse_table("m", &mats.to_string()).expect("table"),
        ..Tables::shipped().expect("tables")
    };
    let m = make_with("boss.brep.json", &part("boss"), &s, &t).expect("made");
    assert!(
        !m.plan.notes.iter().any(|n| n.contains("is rated to")),
        "{:?}",
        m.plan.notes
    );
}
