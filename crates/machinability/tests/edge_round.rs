//! MACH-EDGE-ROUND (CamCraftLabs#291): outside edge rounds and chamfers. The test part
//! `edge_round` (tools/step-reader/make_parts_plain3.py, and tools/solidcraft-parts/edge_round.json
//! for SolidCraft) is a stepped block with a 1/8 in round, a 7 mm round and a 45 degree chamfer
//! on its top edges; turned or mirrored copies of it check the other cases.

mod common;

use common::data;
use machinability::analysis::Analysis;
use machinability::brep::Brep;
use machinability::edgegeo;
use machinability::edges::{self, RULE};
use machinability::{Settings, analyze, reader};

fn part() -> Brep {
    reader::load(&data("parts/edge_round.brep.json")).expect("edge_round")
}

fn findings(a: &Analysis) -> Vec<&findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .collect()
}

fn one<'a>(a: &'a Analysis, needle: &str) -> &'a findings::Finding {
    let all = findings(a);
    let got: Vec<_> = all.iter().filter(|f| f.what.contains(needle)).collect();
    assert_eq!(got.len(), 1, "{needle}: {all:#?}");
    got[0]
}

/// Each point, normal and axis of the part through `f` (a rotation or a mirror); a mirror also
/// turns the triangles, so that their normals still point out.
fn transform(
    b: &Brep,
    f: impl Fn(machinability::geom::V) -> machinability::geom::V,
    mirror: bool,
) -> Brep {
    let mut out = b.clone();
    let o = f([0.0; 3]);
    let dir = |v: machinability::geom::V| {
        let p = f(v);
        [p[0] - o[0], p[1] - o[1], p[2] - o[2]]
    };
    for face in &mut out.faces {
        face.vertices = face.vertices.iter().map(|v| f(*v)).collect();
        face.normal = dir(face.normal);
        face.origin = face.origin.map(&f);
        face.axis = face.axis.map(dir);
        if mirror {
            for t in &mut face.triangles {
                t.swap(1, 2);
            }
        }
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (f(e.a), f(e.b), f(e.mid));
    }
    out
}

#[test]
fn the_test_part_has_a_stock_round_a_costly_round_and_a_stock_chamfer() {
    let a = analyze("edge_round", &part(), &Settings::default()).expect("analyze");
    assert_eq!(findings(&a).len(), 3, "{:#?}", a.report.findings);
    assert_eq!(a.report.findings.len(), 3, "no other rule fires");

    let eighth = one(&a, "(1/8 in) round");
    assert_eq!(eighth.severity, findings::Severity::Note);
    assert!(
        eighth.what.contains("40.0 mm long, from the top"),
        "{}",
        eighth.what
    );
    assert!(
        eighth
            .why
            .text
            .contains("Use a 1/8 in corner-rounding end mill from the top, one pass per edge."),
        "{}",
        eighth.why.text
    );

    let seven = one(&a, "R7.00 mm round");
    assert_eq!(seven.severity, findings::Severity::Costly);
    let (step, n) =
        edgegeo::passes(7.0, std::f64::consts::FRAC_PI_2, 3.0, edges::SCALLOP).expect("passes");
    assert!(
        seven.why.text.contains(&format!(
            "About {n} passes along the edge with an R3 ball end (the smallest tool radius) for a 0.01 mm scallop: a step of {:.2} mm",
            step * 7.0
        )),
        "{}",
        seven.why.text
    );
    assert!(seven.why.text.contains("ball or bull-nose end mill"));
    assert_eq!(
        seven.why.measured.as_deref(),
        Some("R7.00 mm round, not a stock corner-rounding radius")
    );

    let chamfer = one(&a, "chamfer on an edge");
    assert_eq!(chamfer.severity, findings::Severity::Note);
    assert!(
        chamfer.what.contains("at 45.0 deg to the tool axis"),
        "{}",
        chamfer.what
    );
    assert!(
        chamfer.what.contains("a 90 deg chamfer tool"),
        "{}",
        chamfer.what
    );
    assert!(chamfer.why.text.contains("Use a 90 deg chamfer mill"));

    // The rule cites its pages and names the four fixes of the issue.
    let src = chamfer.why.source.document.as_deref().unwrap_or("");
    for page in ["pp. 812, 814", "pp. 18, 20", "p. 313", "p. 11"] {
        assert!(src.contains(page), "{page}: {src}");
    }
    let fixes: Vec<&str> = chamfer.suggestions.iter().map(|s| s.fix.as_str()).collect();
    assert_eq!(fixes.len(), 4);
    assert!(fixes[0].contains("stock corner-rounding size"));
    assert!(fixes[1].contains("Change the round to a chamfer"));
    assert!(fixes[2].contains("break the edge by hand (deburr)"));
    assert!(fixes[3].contains("Accept 3D finishing"));
}

#[test]
fn a_round_on_the_bottom_needs_the_part_turned_and_is_a_setup() {
    // The part mirrored top to bottom: its rounds and chamfer face down.
    let flipped = transform(&part(), |v| [v[0], v[1], 20.0 - v[2]], true);
    let top_only = analyze("flipped", &flipped, &Settings::default()).expect("analyze");
    assert!(
        findings(&top_only).is_empty(),
        "no tool reaches them from the top: {:#?}",
        top_only.report.findings
    );
    assert!(
        top_only
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-UNDERCUT")
    );
    let six = analyze("flipped", &flipped, &common::six_sides()).expect("analyze");
    assert_eq!(six.setup_directions, ["bottom"]);
    let got = findings(&six);
    assert_eq!(got.len(), 3, "{:#?}", six.report.findings);
    for f in got {
        assert!(f.what.contains("from the bottom"), "{}", f.what);
        assert!(
            f.why
                .text
                .contains("The part is turned for this side; the side is counted in the setups."),
            "{}",
            f.why.text
        );
    }
}

#[test]
fn a_chamfer_at_no_stock_angle_is_costly_and_not_also_an_odd_angle() {
    // Turned 10 degrees about Y: the chamfer face is 55 degrees from the top axis (a 70 degree
    // tool) and 35 from the side (a 110 degree tool): no stock chamfer tool.
    let (s, c) = (10f64.to_radians().sin(), 10f64.to_radians().cos());
    let turned = transform(
        &part(),
        |v| [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]],
        false,
    );
    let a = analyze("turned", &turned, &common::six_sides()).expect("analyze");
    let chamfer = one(&a, "chamfer on an edge");
    assert_eq!(
        chamfer.severity,
        findings::Severity::Costly,
        "{}",
        chamfer.what
    );
    assert!(
        chamfer.what.contains("no stock chamfer tool"),
        "{}",
        chamfer.what
    );
    assert!(chamfer.why.text.contains("sine vise or a tilting table"));
    let face = a
        .marks
        .iter()
        .zip(&a.report.findings)
        .find(|(_, f)| f.what.contains("chamfer on an edge"))
        .map(|(m, _)| m.faces.clone())
        .expect("chamfer mark");
    for (m, f) in a.marks.iter().zip(&a.report.findings) {
        if f.rule_id == "MACH-ODD-ANGLE" {
            assert!(
                !m.faces.iter().all(|x| face.contains(x)),
                "the chamfer is also an odd angle: {}",
                f.what
            );
        }
    }
    // The other tilted faces are still odd angles.
    assert!(
        a.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-ODD-ANGLE")
    );
}

#[test]
fn a_round_along_the_tool_axis_is_a_plain_profile() {
    // Turned a quarter about X: the rounds run along Z, cut by the side of an end mill from the
    // top, and the chamfer is a wall.
    let turned = transform(&part(), |v| [v[0], -v[2], v[1]], false);
    let a = analyze("upright", &turned, &Settings::default()).expect("analyze");
    assert!(findings(&a).is_empty(), "{:#?}", a.report.findings);
}

#[test]
fn the_stock_sizes_and_angles() {
    assert_eq!(edges::stock_radius(3.175, true), Some((1, 8)));
    assert_eq!(edges::stock_radius(12.7, true), Some((1, 2)));
    assert_eq!(edges::stock_radius(1.5875, true), Some((1, 16)));
    assert_eq!(edges::stock_radius(3.0, true), None, "3 mm is not 1/8 in");
    assert_eq!(edges::stock_radius(7.0, true), None);
    // A radius read from a mesh is matched within 2 %.
    assert_eq!(edges::stock_radius(3.12, false), Some((1, 8)));
    assert_eq!(edges::stock_radius(3.12, true), None);
    assert_eq!(edges::stock_angle(45.0), Some(90.0));
    assert_eq!(edges::stock_angle(49.0), Some(82.0));
    assert_eq!(edges::stock_angle(60.0), Some(60.0));
    assert_eq!(
        edges::stock_angle(30.0),
        None,
        "a 120 degree tool is not in the sources"
    );
    assert_eq!(edges::stock_angle(35.0), None);
}

#[test]
fn the_cli_reports_the_rule() {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .arg("analyze")
        .arg(data("parts/edge_round.brep.json"))
        .output()
        .expect("run machinability");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(out.matches("[MACH-EDGE-ROUND]").count(), 3, "{out}");
    assert!(
        out.contains("Use a 1/8 in corner-rounding end mill"),
        "{out}"
    );
}
