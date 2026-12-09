//! The calculators of formulas-web against the identities that `data/formulas/formulas.jsonl`
//! lists under "properties", and the error answers. The input values are arbitrary test numbers,
//! not cutting advice.

use std::collections::HashSet;
use std::f64::consts::PI;

use formulas_web::abi;
use formulas_web::calc::{CALCULATORS, calculators_json, compute_json};
use serde_json::Value;

fn ok(id: &str, values: &str) -> Vec<f64> {
    let r: Value = serde_json::from_str(&compute_json(id, values)).unwrap();
    assert_eq!(r["ok"], true, "{id} {values}: {r}");
    r["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["value"].as_f64().unwrap())
        .collect()
}

fn err(id: &str, values: &str) -> String {
    let r: Value = serde_json::from_str(&compute_json(id, values)).unwrap();
    assert_eq!(r["ok"], false, "{id} {values}: {r}");
    r["error"].as_str().unwrap().to_string()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} != {b}");
}

#[test]
fn scallop_forward_and_inverse() {
    // h(2R) = R, and h(s(h)) = h.
    close(ok("scallop-height", r#"{"R":3,"s":6}"#)[0], 3.0);
    let s = ok("scallop-stepover", r#"{"R":3,"h":0.01}"#)[0];
    close(
        ok("scallop-height", &format!(r#"{{"R":3,"s":{s}}}"#))[0],
        0.01,
    );
}

#[test]
fn engagement_angle_and_its_inverse_in_degrees() {
    // phi(D/2) = pi/2, phi(D) = pi; degrees and radians both given.
    let half = ok("engagement-angle", r#"{"ae":5,"D":10}"#);
    close(half[0], 90.0);
    close(half[1], PI / 2.0);
    close(ok("engagement-angle", r#"{"ae":10,"D":10}"#)[0], 180.0);
    // 180 degrees is exactly pi, so the inverse accepts the end of its range.
    close(ok("width-for-angle", r#"{"phi_deg":180,"D":10}"#)[0], 10.0);
    close(ok("width-for-angle", r#"{"phi_deg":90,"D":10}"#)[0], 5.0);
    assert!(err("width-for-angle", r#"{"phi_deg":181,"D":10}"#).contains("engagement angle"));
}

#[test]
fn mean_chip_thickness_of_a_full_slot() {
    // hm(pi) = 2 fz / pi (full slot: ae = D).
    let r = ok("mean-chip-thickness", r#"{"fz":0.1,"ae":8,"D":8}"#);
    close(r[0], 180.0);
    close(r[1], 2.0 * 0.1 / PI);
    // ae = 0 gives phi = 0, where the mean chip thickness is not defined.
    assert!(err("mean-chip-thickness", r#"{"fz":0.1,"ae":0,"D":8}"#).contains("> 0"));
}

#[test]
fn chord_error_and_chord_length_agree() {
    // L(e(theta)) = 2 r sin(theta/2).
    let e = ok("chord-sagitta", r#"{"r":20,"theta_deg":10}"#)[0];
    let l = ok("chord-length", &format!(r#"{{"r":20,"e":{e}}}"#))[0];
    close(l, 2.0 * 20.0 * (10f64.to_radians() / 2.0).sin());
}

#[test]
fn spindle_speed_and_table_feed() {
    // n pi D / 1000 = Vc, and vf = fz z n.
    let r = ok("spindle-speed-feed", r#"{"Vc":1,"D":2,"fz":0.5,"z":3}"#);
    close(r[0] * PI * 2.0 / 1000.0, 1.0);
    close(r[1], 0.5 * 3.0 * r[0]);
}

#[test]
fn wrong_inputs_give_a_clear_error() {
    assert!(err("scallop-height", r#"{"R":3}"#).contains("missing"));
    assert!(err("scallop-height", r#"{"R":3,"s":"1"}"#).contains("not a number"));
    assert!(err("scallop-height", r#"{"R":3,"s":7}"#).contains("stepover"));
    assert!(err("scallop-height", r#"{"R":-1,"s":1}"#).contains("ball radius"));
    assert!(err("spindle-speed-feed", r#"{"Vc":1,"D":2,"fz":0.5,"z":0}"#).contains("teeth"));
    assert!(err("spindle-speed-feed", r#"{"Vc":1,"D":2,"fz":0.5,"z":2.5}"#).contains("teeth"));
    assert!(err("nope", "{}").contains("no calculator"));
    assert!(err("scallop-height", "[1,2]").contains("not a JSON object"));
    assert!(err("scallop-height", "{").contains("not JSON"));
    // A result that overflows is refused, not shown as null: the feed, and the speed itself.
    assert!(
        err("spindle-speed-feed", r#"{"Vc":1,"D":1,"fz":1e308,"z":10}"#).contains("table feed")
    );
    assert!(
        err(
            "spindle-speed-feed",
            r#"{"Vc":1e308,"D":1e-308,"fz":1,"z":1}"#
        )
        .contains("too large")
    );
}

#[test]
fn every_calculator_names_its_record_relation_range_and_source() {
    let list: Value = serde_json::from_str(&calculators_json()).unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), CALCULATORS.len());
    let mut ids = HashSet::new();
    for c in list {
        assert!(
            ids.insert(c["id"].as_str().unwrap().to_string()),
            "unique id"
        );
        for key in ["relation", "valid", "source", "page"] {
            assert!(
                c[key].as_str().is_some_and(|s| !s.is_empty()),
                "{key} of {c}"
            );
        }
    }
    // The record that cites the reference list resolves to its entry there.
    let scallop = list.iter().find(|c| c["id"] == "scallop-height").unwrap();
    assert!(
        scallop["source"]
            .as_str()
            .unwrap()
            .contains("doi 10.26153/tsw/3322")
    );
    // Every formula of the formulas crate has a calculator.
    let used: HashSet<&str> = CALCULATORS.iter().map(|c| c.formula).collect();
    for id in formulas::IMPLEMENTED {
        assert!(used.contains(id), "{id} has no calculator");
    }
}

#[test]
fn the_wasm_interface_round_trips() {
    let id = b"engagement-angle";
    let values = br#"{"ae":5,"D":10}"#;
    let ptr = abi::input_buffer(id.len() + values.len()) as *mut u8;
    // SAFETY: input_buffer made an area of exactly this length at ptr.
    unsafe {
        std::ptr::copy_nonoverlapping(id.as_ptr(), ptr, id.len());
        std::ptr::copy_nonoverlapping(values.as_ptr(), ptr.add(id.len()), values.len());
    }
    let len = abi::compute(id.len(), values.len());
    // SAFETY: output_ptr points to the last result, which is len bytes long.
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), len) };
    let r: Value = serde_json::from_slice(out).unwrap();
    assert_eq!(r["ok"], true);
    // A length larger than the area is refused, not read out of bounds.
    let len = abi::compute(id.len(), values.len() + 1);
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), len) };
    assert!(String::from_utf8_lossy(out).contains("size"));
    let len = abi::calculators();
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), len) };
    assert!(serde_json::from_slice::<Value>(out).unwrap().is_array());
}
