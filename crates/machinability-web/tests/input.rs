//! Bad and unusual input gives a clean answer: an error in the JSON, never a panic.

use machinability_web::{abi, analyze_json, step};
use serde_json::Value;

fn part(name: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn answer(step_text: &str, options: &str) -> Value {
    serde_json::from_str(&analyze_json("x.step", step_text, options)).expect("the answer is JSON")
}

fn error_of(step_text: &str, options: &str) -> String {
    let a = answer(step_text, options);
    assert_eq!(a["ok"], false, "{a}");
    a["error"].as_str().unwrap_or_default().to_string()
}

#[test]
fn not_a_step_file_is_refused_cleanly() {
    assert!(error_of("", "").contains("not a STEP file"));
    assert!(error_of("G0 X1 Y2\nM30\n", "").contains("not a STEP file"));
    assert!(
        error_of("ISO-10303-21;\nHEADER;\nENDSEC;\nEND-ISO-10303-21;\n", "")
            .contains("not a STEP file")
    );
    let cut = part("clean");
    let half = &cut[..cut.len() / 2];
    assert!(!error_of(half, "").is_empty());
    let garbage =
        "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = ((((;\nENDSEC;\nEND-ISO-10303-21;\n";
    assert!(!error_of(garbage, "").is_empty());
}

#[test]
fn a_file_without_a_solid_is_refused_cleanly() {
    let text = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('x'),'2;1');\nFILE_NAME('x','2026-01-01T00:00:00',(''),(''),'','','');\n\
                FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n#1 = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n";
    let e = error_of(text, "");
    assert!(e.contains("no solid"), "{e}");
}

#[test]
fn bad_options_are_refused_cleanly() {
    let text = part("clean");
    assert!(error_of(&text, "{\"directions\":\"+q\"}").contains("axis"));
    assert!(error_of(&text, "{\"tool_min_radius\":-1}").contains("tool radius"));
    assert!(error_of(&text, "{\"nope\":1}").contains("options"));
    assert!(error_of(&text, "{\"stock\":[10,0,5]}").contains("stock"));
    assert!(error_of(&text, "{\"travel\":[10,5]}").contains("options"));
    assert!(error_of(&text, "not json").contains("options"));
}

#[test]
fn options_reach_the_analysis() {
    let text = part("three_setups");
    let six = answer(&text, "{\"directions\":\"6\"}");
    assert_eq!(six["analysis"]["setups"], 3);
    // The default is the top only (CamCraftLabs#261), as "top": the side pockets are out of reach.
    for options in ["", "{}", "{\"directions\":\"top\"}"] {
        let top = answer(&text, options);
        assert_eq!(top["ok"], true);
        assert_eq!(top["analysis"]["setups_text"], "1 setup: top", "{options}");
        let rules: Vec<&str> = top["analysis"]["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter_map(|f| f["rule_id"].as_str())
            .collect();
        assert!(rules.contains(&"MACH-UNDERCUT"), "{rules:?}");
    }
    // The page's 4-axis choice: the rotary reaches the front pocket.
    let four = answer(&text, "{\"directions\":\"4axis-a\"}");
    assert_eq!(four["analysis"]["setups_text"], "2 setups: top, front");
    // A stock block smaller than the part (60 x 40 x 30 mm).
    let small = answer(&text, "{\"stock\":[50,50,50],\"travel\":[500,400,300]}");
    let rules: Vec<&str> = small["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["rule_id"].as_str())
        .collect();
    assert!(
        rules.contains(&"MACH-STOCK") && !rules.contains(&"MACH-TRAVEL"),
        "{rules:?}"
    );
}

#[test]
fn the_z_room_settings_reach_the_envelope_and_mach_near_travel() {
    // three_setups is 60 x 40 x 30 mm; Z: 30 + 20 + 40 = 90 of 100 mm (90 %)
    let text = part("three_setups");
    let a = answer(
        &text,
        "{\"travel\":[600,400,100],\"workholding_height\":20,\"tool_length\":40}",
    );
    assert_eq!(a["ok"], true, "{a}");
    let e = &a["analysis"]["envelope"];
    assert_eq!(e["workholding"], 20.0);
    assert_eq!(e["tool"], 40.0);
    assert_eq!(e["tight"], serde_json::json!([false, false, true]));
    let near: Vec<&str> = a["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|f| f["rule_id"] == "MACH-NEAR-TRAVEL")
        .filter_map(|f| f["what"].as_str())
        .collect();
    assert_eq!(near.len(), 1, "{near:?}");
    assert!(near[0].contains("Z: 90 of 100 mm, 90%"), "{near:?}");
    // without a travel there is no envelope
    assert!(answer(&text, "")["analysis"]["envelope"].is_null());
    assert!(error_of(&text, "{\"tool_length\":-5}").contains("tool length"));
    assert!(error_of(&text, "{\"workholding_height\":1e9}").contains("vise or fixture height"));
}

#[test]
fn an_inch_file_is_scaled_to_millimetres() {
    let mm = part("deep_hole");
    let inch = mm.replace(
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )",
        "( CONVERSION_BASED_UNIT('INCH',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    assert_ne!(mm, inch, "the unit entity was not found");
    assert_eq!(step::unit_scale(&inch), Ok(25.4));
    let (a, b) = (
        step::read(&mm).expect("mm"),
        step::read(&inch).expect("inch"),
    );
    let ((alo, ahi), (blo, bhi)) = (a.bbox(), b.bbox());
    for k in 0..3 {
        let (sa, sb) = (ahi[k] - alo[k], bhi[k] - blo[k]);
        assert!(
            (sb - 25.4 * sa).abs() < 1e-6 * sb,
            "axis {k}: {sb} vs 25.4 x {sa}"
        );
    }
    let want = a.volume * 25.4f64.powi(3);
    assert!(
        (b.volume - want).abs() < 1e-3 * want,
        "volume {} vs {want}",
        b.volume
    );
}

const MM_UNIT: &str = "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )";

#[test]
fn a_metre_file_is_scaled_to_millimetres() {
    let mm = part("deep_hole");
    let metre = mm.replace(
        MM_UNIT,
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) )",
    );
    assert_ne!(mm, metre, "the unit entity was not found");
    assert_eq!(step::unit_scale(&metre), Ok(1000.0));
    assert_eq!(step::unit_scale(&mm), Ok(1.0));
    let (a, b) = (
        step::read(&mm).expect("mm"),
        step::read(&metre).expect("metre"),
    );
    let ((alo, ahi), (blo, bhi)) = (a.bbox(), b.bbox());
    for k in 0..3 {
        let (sa, sb) = (ahi[k] - alo[k], bhi[k] - blo[k]);
        assert!(
            (sb - 1000.0 * sa).abs() < 1e-6 * sb,
            "axis {k}: {sb} vs {sa}"
        );
    }
}

#[test]
fn an_unknown_length_unit_is_refused() {
    let mm = part("deep_hole");
    let centi = mm.replace(
        MM_UNIT,
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) )",
    );
    let foot = mm.replace(
        MM_UNIT,
        "( CONVERSION_BASED_UNIT('FOOT',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    let none = mm.replace(MM_UNIT, "( NAMED_UNIT(*) )");
    for (text, want) in [
        (&centi, "CENTI"),
        (&foot, "foot"),
        (&none, "no length unit"),
    ] {
        assert_ne!(&mm, text, "the unit entity was not found");
        let e = error_of(text, "");
        assert!(e.contains(want), "{e}");
    }
}

const RADIAN_UNIT: &str = "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );";

/// Many CAD exporters write a degree angle unit; it is not a length unit and must not refuse
/// the file, whether it comes before or after the length unit.
#[test]
fn a_degree_angle_unit_is_not_a_length_unit() {
    let mm = part("deep_hole");
    let degree = "( CONVERSION_BASED_UNIT('DEGREE',#900001) NAMED_UNIT(#900002) PLANE_ANGLE_UNIT() );\n\
                  #900001 = PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925199433),#900003);\n\
                  #900002 = DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.);\n\
                  #900003 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );";
    let after = mm.replace(RADIAN_UNIT, degree);
    assert_ne!(mm, after, "the angle unit entity was not found");
    let before = after.replacen("DATA;", &format!("DATA;\n#900004 = {degree}"), 1);
    for text in [&after, &before] {
        assert_eq!(step::unit_scale(text), Ok(1.0));
        assert_eq!(answer(text, "")["ok"], true);
    }
    let inch = after.replace(
        MM_UNIT,
        "( CONVERSION_BASED_UNIT('INCH',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    assert_eq!(step::unit_scale(&inch), Ok(25.4));
    let inch_before = before.replace(
        MM_UNIT,
        "( CONVERSION_BASED_UNIT('INCH',#1) LENGTH_UNIT() NAMED_UNIT(*) )",
    );
    assert_eq!(step::unit_scale(&inch_before), Ok(25.4));
}

#[test]
fn an_open_shell_is_refused() {
    let text = part("deep_hole").replacen("CLOSED_SHELL", "OPEN_SHELL", 1);
    assert!(error_of(&text, "").contains("open shell"));
}

/// Turns the side of every face. The mesh then comes out inside-out and the reader must turn
/// it back: same volume, normals, concave flags and findings as the original.
#[test]
fn an_inside_out_part_reads_like_the_original() {
    for name in ["deep_hole", "three_setups"] {
        let text = part(name);
        let flipped: String = text
            .lines()
            .map(|l| {
                match (
                    l.contains("ADVANCED_FACE("),
                    l.strip_suffix(".T.);"),
                    l.strip_suffix(".F.);"),
                ) {
                    (true, Some(h), _) => format!("{h}.F.);"),
                    (true, _, Some(h)) => format!("{h}.T.);"),
                    _ => l.to_string(),
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_ne!(text.trim_end(), flipped.trim_end(), "no face was flipped");
        let (a, b) = (
            step::read(&text).expect("a"),
            step::read(&flipped).expect("b"),
        );
        assert!((a.volume - b.volume).abs() < 1e-6 * a.volume);
        assert_eq!(a.faces.len(), b.faces.len());
        let mut turned = 0;
        for (fa, fb) in a.faces.iter().zip(&b.faces) {
            assert_eq!(fa.concave, fb.concave, "face {} concave", fa.id);
            for k in 0..3 {
                assert!(
                    (fa.normal[k] - fb.normal[k]).abs() < 1e-6,
                    "face {} normal",
                    fa.id
                );
            }
            if fa.triangles != fb.triangles {
                turned += 1;
            }
        }
        for (ea, eb) in a.edges.iter().zip(&b.edges) {
            let (na, nb) = (ea.normals.expect("normals"), eb.normals.expect("normals"));
            for (x, y) in na.iter().flatten().zip(nb.iter().flatten()) {
                assert!((x - y).abs() < 1e-6, "edge normals {na:?} {nb:?}");
            }
        }
        assert!(
            turned > 0,
            "{name}: the flip did not reach the inside-out branch"
        );
        let findings = |t: &str| answer(t, "")["analysis"]["report"]["findings"].to_string();
        assert_eq!(findings(&text), findings(&flipped));
    }
}

/// Raw 0xFF bytes in the text (not UTF-8): the page reads them as ISO-8859-1.
#[test]
fn a_non_utf8_step_file_is_read_as_latin1() {
    let text = part("deep_hole");
    let mut bytes = text.clone().into_bytes();
    let at = text.find("FILE_NAME('").expect("FILE_NAME") + "FILE_NAME('".len();
    bytes.insert(at, 0xFF);
    assert!(std::str::from_utf8(&bytes).is_err());
    let name = b"x.step";
    let dst = abi::input_buffer(name.len() + bytes.len()).cast_mut();
    // SAFETY: input_buffer made the area exactly this long; nothing else uses it meanwhile.
    unsafe {
        std::ptr::copy_nonoverlapping(name.as_ptr(), dst, name.len());
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.add(name.len()), bytes.len());
    }
    let n = abi::analyze(name.len(), 0, bytes.len());
    // SAFETY: output_ptr and n are the answer that analyze has just set.
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), n) };
    let a: Value = serde_json::from_slice(out).expect("JSON");
    assert_eq!(a["ok"], true, "{a}");
    assert_eq!(
        a["analysis"]["report"]["findings"],
        answer(&text, "")["analysis"]["report"]["findings"]
    );
}

#[test]
fn the_answer_carries_the_mesh_and_the_marks() {
    let a = answer(&part("sharp_corner"), "");
    assert_eq!(a["ok"], true);
    let faces = a["faces"].as_array().expect("faces");
    assert_eq!(faces.len(), 11);
    for f in faces {
        let (p, t) = (f["p"].as_array().expect("p"), f["t"].as_array().expect("t"));
        assert!(p.len() % 3 == 0 && t.len() % 3 == 0 && !t.is_empty());
        assert!(
            t.iter()
                .all(|i| (i.as_u64().unwrap_or(u64::MAX) as usize) < p.len() / 3)
        );
    }
    let marks = a["analysis"]["marks"].as_array().expect("marks");
    assert_eq!(marks.len(), 4);
    assert!(
        marks
            .iter()
            .all(|m| !m["faces"].as_array().expect("faces").is_empty())
    );
}

#[test]
fn the_page_gets_the_machine_list() {
    let v: Value =
        serde_json::from_str(&machinability_web::machines_json()).expect("the list is JSON");
    assert_eq!(v["ok"], true, "{v}");
    let list = v["machines"].as_array().expect("machines");
    let m = list
        .iter()
        .find(|m| m["id"] == "tormach-770mx")
        .expect("the 770MX");
    assert_eq!(m["travel_mm"], serde_json::json!([355.6, 190.5, 336.55]));
    assert_eq!(m["maker"], "Tormach");
    // The same list through the WebAssembly interface.
    let n = abi::machines();
    // SAFETY: output_ptr and n are the answer that machines has just set.
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), n) };
    let w: Value = serde_json::from_slice(out).expect("JSON");
    assert_eq!(w, v);
}
