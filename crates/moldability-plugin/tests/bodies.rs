//! What the details say of the bodies that were checked (CamCraftLabs#1512).
//! Provenance: our own tests on our own parts.

use moldability_plugin::options::settings;
use serde_json::json;

/// CamCraftLabs#1512: the details name every body the check took when the design has more than
/// one, and stand quiet about it when there is only one.
#[test]
fn the_details_name_every_body_the_check_took() {
    let path = format!(
        "{}/../../data/mold/parts/boss.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("boss.brep.json");
    let brep = machinability::brep::Brep::from_json(&text).expect("brep");
    let s = settings(&json!({"process": "injection"})).expect("settings");
    let c = mold::check(&path, &brep, &s).expect("check");
    let two = moldability_plugin::report::summary_lines(&c, &["Box".into(), "Lid".into()], 0);
    let all = two.join(" ");
    assert!(all.contains("Box, Lid (2 bodies, all checked)."), "{all}");
    let one = moldability_plugin::report::summary_lines(&c, &["Box".into()], 0);
    assert!(one.iter().any(|l| l.contains("Box")), "{one:?}");
    assert!(
        !one.iter().any(|l| l.contains("bodies, all checked")),
        "{one:?}"
    );
}
