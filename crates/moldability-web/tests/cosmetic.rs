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
        let (s, _) = moldability_web::report::settings(&values.to_string()).unwrap();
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
fn bad_cosmetic_faces_are_refused() {
    for bad in [
        json!({"cosmetic_faces":"top"}),
        json!({"cosmetic_faces":[0]}),
    ] {
        let error = moldability_web::report::settings(&bad.to_string()).unwrap_err();
        // Words, not the name of the option in the code (CamCraftLabs#1703).
        assert!(!error.contains("cosmetic_faces"), "{error}");
    }
}
