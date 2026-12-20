//! Tests of the machine list: the coolant of a machine and the short lengths.

use super::*;

#[test]
fn the_given_coolant_wins_then_the_machine_then_flood() {
    assert_eq!(coolant_for(None, None), Coolant::Flood);
    assert_eq!(coolant_for(Some(Coolant::Mist), None), Coolant::Mist);
    assert_eq!(
        coolant_for(Some(Coolant::Mist), Some(Coolant::Dry)),
        Coolant::Dry
    );
    assert_eq!(coolant_for(None, Some(Coolant::Air)), Coolant::Air);
}

#[test]
fn a_machine_reads_its_coolant_when_the_data_gives_one() {
    let j = r#"{"id":"x","maker":"M","model":"X","kind":"mill","travel_mm":[1,2,3],"units":"mm","published":"1 x 2 x 3 mm","source":"s","read":"2026-12-11","coolant":"mist","coolant_source":"the maker's page"}"#;
    let m: Machine = serde_json::from_str(j).expect("machine");
    assert_eq!(m.coolant, Some(Coolant::Mist));
    let out = serde_json::to_value(&m).expect("json");
    assert_eq!(out["coolant"], "mist");
    let plain: Machine = serde_json::from_str(&j.replace(
        r#","coolant":"mist","coolant_source":"the maker's page""#,
        "",
    ))
    .expect("machine");
    assert_eq!(plain.coolant, None);
    assert!(
        serde_json::to_value(&plain)
            .expect("json")
            .get("coolant")
            .is_none()
    );
}

#[test]
fn short_lengths() {
    assert_eq!(short(14.0), "14");
    assert_eq!(short(7.5), "7.5");
    assert_eq!(short(13.25), "13.25");
    assert_eq!(short(336.55), "336.55");
}
