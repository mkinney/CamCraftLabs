//! Tests of "Apply fix" on the page (CamCraftLabs#264): the page's own exact fillet on the
//! MACH-SHARP-CORNER test parts, the check after it, and the cases it must refuse.

use machinability_web::{fillet, fix_json, step};
use serde_json::{Value, json};
use std::path::PathBuf;

fn read(dir: &str, name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/machinability")
        .join(dir)
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn part(name: &str) -> String {
    read("parts", name)
}

/// The page's fix and SolidCraft's fix of the same corners (data/machinability/fixed, made by
/// `machinability fix`, tools/solidcraft-parts/make_fixed.sh) read by the same reader: the same
/// part, so the same volume. The mesh of the round faces is a little off the true surface in
/// both, which is why the volume grows by a little more than the exact fillets.
fn same_as_solidcraft(v: &Value, name: &str) {
    let theirs = step::read(&read("fixed", name)).expect("the SolidCraft fix reads");
    let ours = v["outcome"]["volume_after"].as_f64().expect("after");
    assert!(
        (ours - theirs.volume).abs() < 1e-6 * theirs.volume,
        "{ours} vs {}",
        theirs.volume
    );
}

/// The fix with the settings the stored fixed parts were made with (before CamCraftLabs#261
/// changed the defaults to a 3 mm tool and the top only): a 1 mm tool, so R1.3 by default, and
/// the six sides, where slot_plate's thin wall is found.
fn fix(name: &str, mut request: Value) -> Value {
    if request.get("options").is_none() {
        request["options"] = json!({ "tool_min_radius": 1.0, "directions": "6" });
    }
    serde_json::from_str(&fix_json(name, &part(name), &request.to_string())).expect("JSON answer")
}

fn rules(v: &Value) -> Vec<String> {
    v["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|f| f["rule_id"].as_str().unwrap_or("").to_string())
        .collect()
}

fn grown(v: &Value) -> f64 {
    let o = &v["outcome"];
    o["volume_after"].as_f64().expect("after") - o["volume_before"].as_f64().expect("before")
}

/// The changed STEP is a closed solid that the reader takes again, with a round face per corner.
fn rereads(v: &Value, faces_before: usize, corners: usize) {
    let text = v["step"].as_str().expect("step text");
    assert!(text.contains("MANIFOLD_SOLID_BREP") && !text.contains("OPEN_SHELL"));
    let b = step::read(text).expect("the changed STEP reads again");
    assert_eq!(b.faces.len(), faces_before + corners);
    let round = b
        .faces
        .iter()
        .filter(|f| f.kind == "cylinder" && f.concave == Some(true))
        .count();
    assert!(round >= corners, "{round} round faces");
}

#[test]
fn sharp_corner_all_corners_are_rounded_and_the_finding_is_gone() {
    let before = step::read(&part("sharp_corner.step")).expect("read");
    let v = fix(
        "sharp_corner.step",
        json!({ "rule": "MACH-SHARP-CORNER", "stamp": "2026-12-10T00:00:00" }),
    );
    assert_eq!(v["ok"], true, "{v}");
    assert!(
        !rules(&v).iter().any(|r| r == "MACH-SHARP-CORNER"),
        "{:?}",
        rules(&v)
    );
    let o = &v["outcome"];
    assert_eq!(o["corners"], 4);
    assert_eq!(o["gone"].as_array().map(Vec::len), Some(4));
    // Default radius 1.3 x the smallest tool radius (1.0 mm): 1.3 mm.
    assert!((o["radius"].as_f64().unwrap_or(0.0) - 1.3).abs() < 1e-12);
    // The CLI's SolidCraft fix of the same part added 11.606 mm^3 (docs/decisions/264-apply-fix.md).
    let expected = o["volume_expected"].as_f64().expect("expected");
    assert!(
        (grown(&v) - expected).abs() < 0.05 * expected,
        "{} vs {expected}",
        grown(&v)
    );
    same_as_solidcraft(&v, "sharp_corner.step");
    assert!(expected > 1.0 && expected < 100.0, "{expected}");
    assert_eq!(v["analysis"]["score"], 100.0);
    assert!(
        v["step"]
            .as_str()
            .unwrap_or("")
            .contains("2026-12-10T00:00:00")
    );
    rereads(&v, before.faces.len(), 4);
}

#[test]
fn slot_plate_one_group_fixes_every_slot_corner_and_keeps_the_thin_wall() {
    let before = step::read(&part("slot_plate.step")).expect("read");
    let v = fix(
        "slot_plate.step",
        json!({ "rule": "MACH-SHARP-CORNER", "like": 1 }),
    );
    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(rules(&v), vec!["MACH-THIN-WALL"]);
    let o = &v["outcome"];
    assert_eq!(o["corners"], 72);
    assert_eq!(o["gone"].as_array().map(Vec::len), Some(72));
    assert_eq!(o["kept"].as_array().map(Vec::len), Some(1));
    assert_eq!(o["new"].as_array().map(Vec::len), Some(0));
    // 72 corners, 4 mm deep, R1.3: 72 x 4 x 1.69 x (1 - pi/4) = 104.45 mm^3.
    let exact = 72.0 * 4.0 * 1.3 * 1.3 * (1.0 - std::f64::consts::FRAC_PI_4);
    assert!((o["volume_expected"].as_f64().unwrap_or(0.0) - exact).abs() < 1e-6);
    assert!((grown(&v) - exact).abs() < 0.05 * exact, "{}", grown(&v));
    same_as_solidcraft(&v, "slot_plate.step");
    rereads(&v, before.faces.len(), 72);
}

#[test]
fn one_finding_with_a_given_radius() {
    let v = fix(
        "sharp_corner.step",
        json!({ "rule": "MACH-SHARP-CORNER", "findings": [1], "radius": 2.0 }),
    );
    assert_eq!(v["ok"], true, "{v}");
    let o = &v["outcome"];
    assert_eq!(o["corners"], 1);
    assert_eq!(o["gone"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        rules(&v)
            .iter()
            .filter(|r| *r == "MACH-SHARP-CORNER")
            .count(),
        3
    );
}

/// One slot-plate corner: only that corner is gone. The thin-wall finding is still there even
/// though the fillet moves its marker point, and the neighbouring corner 4 mm away (not picked)
/// neither hides the picked corner nor makes the fix refused (review of PR 287).
#[test]
fn one_slot_plate_corner_is_the_only_finding_gone() {
    for radius in [1.3, 1.6, 1.9] {
        let v = fix(
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "findings": [1], "radius": radius }),
        );
        assert_eq!(v["ok"], true, "R{radius}: {v}");
        let o = &v["outcome"];
        let list = |k: &str| -> Vec<String> {
            o[k].as_array()
                .expect("list")
                .iter()
                .map(|l| l["rule_id"].as_str().unwrap_or("").to_string())
                .collect()
        };
        assert_eq!(list("gone"), vec!["MACH-SHARP-CORNER"], "R{radius}");
        assert_eq!(list("new"), Vec::<String>::new(), "R{radius}");
        assert_eq!(list("kept").len(), 72, "R{radius}");
        assert!(
            list("kept").iter().any(|r| r == "MACH-THIN-WALL"),
            "R{radius}"
        );
        assert_eq!(rules(&v).len(), 72, "R{radius}");
    }
}

#[test]
fn the_fix_refuses_what_it_cannot_do_exactly() {
    let cases = [
        (
            "slot_plate.step",
            json!({ "rule": "MACH-THIN-WALL" }),
            "only MACH-SHARP-CORNER",
        ),
        (
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "radius": 2.5 }),
            "too short",
        ),
        (
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "radius": 0 }),
            "above 0",
        ),
        (
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "findings": [1], "like": 1 }),
            "not both",
        ),
        (
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "findings": [999] }),
            "findings 1 to",
        ),
        (
            "slot_plate.step",
            json!({ "rule": "MACH-SHARP-CORNER", "findings": [73] }),
            "not MACH-SHARP-CORNER",
        ),
        (
            "clean.step",
            json!({ "rule": "MACH-SHARP-CORNER" }),
            "no MACH-SHARP-CORNER finding",
        ),
        (
            "clean.step",
            json!({ "rule": "MACH-SHARP-CORNER", "colour": 1 }),
            "unknown field",
        ),
    ];
    for (name, request, why) in cases {
        let v = fix(name, request.clone());
        assert_eq!(v["ok"], false, "{name} {request}");
        let e = v["error"].as_str().unwrap_or("");
        assert!(e.contains(why), "{name} {request}: {e}");
        assert!(v.get("step").is_none());
    }
}

/// CamCraftLabs#334: a radius too large for the walls is refused with the radius tried and the
/// largest one that fits. The slot plate's slot ends are 4 mm wide and take two fillets each, so
/// a radius fits below 2 mm (less the 1 micrometre the shortened wall must keep): R1.95 is the
/// largest step of the Corner radius field under it, and the retry with it fixes all 72 corners.
#[test]
fn a_too_large_radius_names_the_radius_tried_and_the_one_that_fits() {
    let v = fix(
        "slot_plate.step",
        json!({ "rule": "MACH-SHARP-CORNER", "like": 1, "radius": 2.5 }),
    );
    assert_eq!(v["ok"], false, "{v}");
    let e = v["error"].as_str().unwrap_or("");
    assert!(e.contains("too short"), "{e}");
    assert!(e.contains("R2.5 was tried"), "{e}");
    assert!(
        e.contains("the largest radius that fits these corners is R1.95"),
        "{e}"
    );
    assert_eq!(v["radius_tried"], 2.5);
    assert_eq!(v["radius_fits"], 1.95);
    assert!(v.get("step").is_none());
    let again = fix(
        "slot_plate.step",
        json!({ "rule": "MACH-SHARP-CORNER", "like": 1, "radius": 1.95 }),
    );
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(again["outcome"]["corners"], 72);
    assert_eq!(again["outcome"]["gone"].as_array().map(Vec::len), Some(72));
}

/// The limit is exact: just under it the fillets of the slot plate's slot ends fit, at it they
/// do not, and one corner alone has the whole 4 mm wall to itself.
#[test]
fn the_largest_radius_is_the_limit_of_the_walls() {
    let text = part("slot_plate.step");
    let b = step::read(&text).expect("read");
    let far = fix(
        "slot_plate.step",
        json!({ "rule": "MACH-SHARP-CORNER", "like": 1, "radius": 9.0 }),
    );
    assert_eq!(far["radius_fits"], 1.95, "{far}");
    let a = machinability::analyze(
        "slot_plate.step",
        &b,
        &machinability::settings::Settings::default(),
    )
    .expect("analyze");
    let corners: Vec<_> = a
        .report
        .findings
        .iter()
        .zip(&a.marks)
        .filter(|(f, _)| f.rule_id == "MACH-SHARP-CORNER")
        .map(|(_, m)| m.at)
        .collect();
    assert_eq!(corners.len(), 72);
    let all = fillet::largest_radius(&text, &b, &corners).expect("limit");
    assert!((all - 1.9995).abs() < 1e-6, "{all}");
    let one = fillet::largest_radius(&text, &b, &corners[..1]).expect("limit");
    assert!((one - 3.999).abs() < 1e-6, "{one}");
    assert!(fillet::fillet(&text, &b, &corners, all - 1e-3, "x").is_ok());
    let e = fillet::fillet(&text, &b, &corners, all + 1e-3, "x").expect_err("too large");
    assert!(e.contains("too short"), "{e}");
}

/// A refusal that is not about the size of the radius gives no radius to try.
#[test]
fn other_refusals_offer_no_radius() {
    let v = fix("clean.step", json!({ "rule": "MACH-SHARP-CORNER" }));
    assert_eq!(v["ok"], false);
    assert!(
        v.get("radius_fits").is_none() && v.get("radius_tried").is_none(),
        "{v}"
    );
}

#[test]
fn an_outside_corner_and_an_inch_file_are_refused() {
    let text = part("clean.step");
    let b = step::read(&text).expect("read");
    let outside = b
        .edges
        .iter()
        .find(|e| e.faces.len() == 2)
        .expect("an edge")
        .mid;
    let e = fillet::fillet(&text, &b, &[outside], 1.0, "x").expect_err("outside corner");
    assert!(e.contains("not an inside corner"), "{e}");
    let inch = text.replace(
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )",
        "( CONVERSION_BASED_UNIT('INCH',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    assert_ne!(inch, text, "clean.step names its unit as the test expects");
    let e = fillet::fillet(&inch, &b, &[outside], 1.0, "x").expect_err("inch");
    assert!(e.contains("inches"), "{e}");
    let e = fillet::fillet(&text, &b, &[[1e6, 0.0, 0.0]], 1.0, "x").expect_err("no edge");
    assert!(e.contains("no edge"), "{e}");
}
