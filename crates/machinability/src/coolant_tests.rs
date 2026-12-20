//! Coolant parsing, serialization and feature-list regression tests.
//! Provenance: our own tests (CamCraftLabs#290, #711).

use super::*;

#[test]
fn the_choices_read_and_order() {
    assert_eq!(parse("Flood"), Ok(Coolant::Flood));
    assert_eq!(parse(" mist "), Ok(Coolant::Mist));
    assert_eq!(parse("air blast"), Ok(Coolant::Air));
    assert_eq!(parse("dry"), Ok(Coolant::Dry));
    assert_eq!(parse("none"), Ok(Coolant::Dry));
    assert!(parse("oil").is_err_and(|e| e.contains("flood, mist, air or none")));
    assert!(Coolant::Dry < Coolant::Air && Coolant::Air < Coolant::Mist);
    assert!(Coolant::Mist < Coolant::Flood);
    assert_eq!(Coolant::default(), Coolant::Flood);
    for c in ALL {
        assert_eq!(parse(c.id()), Ok(c));
    }
}

#[test]
fn the_ids_are_the_json_names() {
    for c in ALL {
        let j = serde_json::to_string(&c).expect("json");
        assert_eq!(j, format!("\"{}\"", c.id()));
        let back: Coolant = serde_json::from_str(&j).expect("back");
        assert_eq!(back, c);
    }
    let dry: Coolant = serde_json::from_str("\"dry\"").expect("dry");
    assert_eq!(dry, Coolant::Dry);
}

#[test]
fn a_long_list_is_cut_and_counted() {
    let list: Vec<Feature> = (0..8)
        .map(|i| Feature {
            text: format!("f{i}"),
            faces: vec![i],
        })
        .collect();
    assert_eq!(feature_list(&list), "f0; f1; f2; f3; f4; f5; and 2 more");
    assert_eq!(feature_list(&list[..2]), "f0; f1");
}
