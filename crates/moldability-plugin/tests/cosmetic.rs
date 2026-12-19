//! Provenance: our fixture regression for Bayer Table 2-1 limits through user settings.
use machinability::{brep::Brep, geom::Mesh};
use mold::{material, rib_limits::Limits, sample::Field};
use serde_json::json;

#[test]
fn cosmetic_face_settings_reach_the_resin_check() {
    let b = Brep::from_json(include_str!(
        "../../../data/mold/test-parts/ribs_wide.brep.json"
    ))
    .unwrap();
    let field = Field::compute(&Mesh::from_brep(&b), 1.0);
    let (_, material) = material::lookup("abs").unwrap();
    let run = |values: serde_json::Value| {
        let s = moldability_plugin::options::settings(&values).unwrap();
        mold::ribs::check(
            &mold::rules::rules().unwrap(),
            &b,
            &field,
            2.0,
            s.pull,
            &Limits {
                material: &material,
                settings: &s,
                field: &field,
            },
        )
        .unwrap()
        .len()
    };
    assert_eq!(run(json!({"material":"abs"})), 0);
    assert_eq!(run(json!({"material":"abs", "cosmetic_faces":"F0"})), 2);
    assert_eq!(
        run(json!({"material":"abs", "cosmetic_faces":"F0", "texture_depth":0.05})),
        0
    );
}

#[test]
fn cosmetic_faces_are_visible_saved_and_validated() {
    use moldability_plugin::options::*;
    let values = json!({"cosmetic_faces":"F0,F7"});
    assert_eq!(
        check_schema().unwrap()["properties"]["cosmetic_faces"]["type"],
        "string"
    );
    let saved = settings_to_save(&values).unwrap();
    assert_eq!(settings(&saved).unwrap().cosmetic_faces, vec![0, 7]);
    for bad in [
        json!({"cosmetic_faces":"top"}),
        json!({"cosmetic_faces":[0]}),
    ] {
        assert!(settings(&bad).unwrap_err().contains("cosmetic_faces"));
    }
    assert!(
        settings(&json!({"cosmetic_faces":""}))
            .unwrap()
            .cosmetic_faces
            .is_empty()
    );
}
