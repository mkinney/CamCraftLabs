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
    for page in [
        "B94.19), p. 812",
        "120 degrees, pp. 44, 100",
        "deburring, pp. 18, 20",
        "p. 313",
        "p. 11",
    ] {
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

/// What a finding from a side other than the top says about the setups, against the setups the
/// analysis chose.
fn check_setup_words(a: &Analysis) -> (usize, usize) {
    let (mut counted, mut more) = (0, 0);
    for f in findings(a) {
        let from = f.what.split("from the ").nth(1).unwrap_or("");
        let side = from.split(':').next().unwrap_or("").trim();
        if side == "top" {
            continue;
        }
        if a.setup_directions.iter().any(|d| d == side) {
            assert!(
                f.why.text.contains("the side is counted in the setups."),
                "{side} is a setup: {}",
                f.why.text
            );
            counted += 1;
        } else {
            assert!(
                f.why
                    .text
                    .contains("it is one setup more than the setups of the rest of the part."),
                "{side} is not a setup ({:?}): {}",
                a.setup_directions,
                f.why.text
            );
            more += 1;
        }
    }
    (counted, more)
}

#[test]
fn a_side_that_is_not_a_setup_is_one_setup_more() {
    // Turned 4 degrees about Y: the chamfer face is 41 degrees from the top axis (a 98 degree
    // tool, not stock) and 49 from the +X side (an 82 degree countersink). The chamfer is
    // reported from +X, where a stock tool fits, though the rest of the part needs no +X setup.
    let (s, c) = (4f64.to_radians().sin(), 4f64.to_radians().cos());
    let turned = transform(
        &part(),
        |v| [c * v[0] - s * v[2], v[1], s * v[0] + c * v[2]],
        false,
    );
    let a = analyze("turned4", &turned, &common::six_sides()).expect("analyze");
    let chamfer = one(&a, "chamfer on an edge");
    assert!(
        chamfer.what.contains("a 82 deg chamfer tool"),
        "{}",
        chamfer.what
    );
    let (_, more) = check_setup_words(&a);
    assert!(more >= 1, "{:?}: {:#?}", a.setup_directions, findings(&a));
    // The mirrored part of the test above: its sides are setups, and the findings say so.
    let flipped = transform(&part(), |v| [v[0], v[1], 20.0 - v[2]], true);
    let six = analyze("flipped", &flipped, &common::six_sides()).expect("analyze");
    assert_eq!(check_setup_words(&six), (3, 0));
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
    // The Shars 2022 catalogue p. 44 sizes beyond the ANSI list of MH p. 812.
    assert_eq!(edges::stock_radius(0.79375, true), Some((1, 32)));
    assert_eq!(edges::stock_radius(7.14375, true), Some((9, 32)));
    assert_eq!(edges::stock_radius(14.2875, true), Some((9, 16)));
    assert_eq!(edges::stock_radius(15.875, true), Some((5, 8)));
    assert_eq!(edges::stock_radius(19.05, true), Some((3, 4)));
    assert_eq!(edges::stock_radius(3.0, true), None, "3 mm is not 1/8 in");
    assert_eq!(edges::stock_radius(7.0, true), None, "7 mm is not 9/32 in");
    // No catalogue read lists a metric corner-rounding radius.
    for mm in [0.5, 1.0, 2.0, 3.0, 5.0] {
        assert_eq!(edges::stock_radius(mm, true), None, "{mm} mm");
    }
    // A radius read from a mesh is matched within 2 %.
    assert_eq!(edges::stock_radius(3.12, false), Some((1, 8)));
    assert_eq!(edges::stock_radius(3.12, true), None);
    assert_eq!(edges::stock_angle(45.0), Some(90.0));
    assert_eq!(edges::stock_angle(49.0), Some(82.0));
    assert_eq!(edges::stock_angle(60.0), Some(60.0));
    // The 100 and 120 degree chamfer mills of the Shars catalogue p. 100.
    assert_eq!(edges::stock_angle(40.0), Some(100.0));
    assert_eq!(edges::stock_angle(30.0), Some(120.0));
    assert_eq!(edges::stock_angle(35.0), None, "no 110 degree tool");
    assert_eq!(
        edges::stock_angle(67.5),
        None,
        "the 45 degree double-angle cutters are arbor cutters, not shank tools"
    );
}

/// The part scaled by `k` about the origin, its radii and areas too.
fn scaled(b: &Brep, k: f64) -> Brep {
    let mut out = transform(b, |v| [k * v[0], k * v[1], k * v[2]], false);
    for f in &mut out.faces {
        f.radius = f.radius.map(|r| k * r);
        f.area *= k * k;
    }
    out.volume *= k * k * k;
    out
}

#[test]
fn a_round_larger_than_any_stock_cutter_says_so() {
    // Three times the size: R9.525 (3/8 in, stock) and R21, more than the 3/4 in of the
    // largest stock cutter.
    let a = analyze("big", &scaled(&part(), 3.0), &Settings::default()).expect("analyze");
    let small = one(&a, "(3/8 in) round");
    assert_eq!(small.severity, findings::Severity::Note);
    let big = one(&a, "R21.00 mm round");
    assert_eq!(big.severity, findings::Severity::Costly);
    assert!(
        big.why
            .text
            .contains("It is larger than the largest stock cutter (3/4 in)."),
        "{}",
        big.why.text
    );
    // At the test part's size the R7 round is within the stock range: no such sentence.
    let a = analyze("edge_round", &part(), &Settings::default()).expect("analyze");
    assert!(!one(&a, "R7.00 mm round").why.text.contains("larger than"));
}

#[test]
fn no_pass_count_when_the_tool_is_smaller_than_the_scallop() {
    let s = Settings {
        tool_min_radius: 0.005,
        ..Settings::default()
    };
    let a = analyze("edge_round", &part(), &s).expect("analyze");
    let seven = one(&a, "R7.00 mm round");
    assert!(
        seven.why.text.contains(
            "No pass count is given: the smallest tool radius (R0.005 mm) must be larger than the 0.01 mm scallop."
        ),
        "{}",
        seven.why.text
    );
    assert!(!seven.why.text.contains("About "), "{}", seven.why.text);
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
    // The score table's row (title, short id, 3 findings) and one card per finding (#282 layout).
    assert!(
        out.lines()
            .any(|l| l.contains("Outside edge round or chamfer EDGE-ROUND")
                && l.split_whitespace().rev().nth(1) == Some("3")),
        "{out}"
    );
    assert_eq!(
        out.matches("  Outside edge round or chamfer  ").count(),
        3,
        "{out}"
    );
    // The card wraps its text, so compare with the line breaks taken out.
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("Use a 1/8 in corner-rounding end mill"),
        "{out}"
    );
}
