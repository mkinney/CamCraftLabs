//! MACH-EDGE-CHAMFER (CamCraftLabs#425): outside chamfers. The test part `edge_chamfer`
//! (tools/step-reader/make_parts_plain3.py, and tools/solidcraft-parts/edge_chamfer.json for
//! SolidCraft) is a block with a 45 degree chamfer (a stock 90 degree chamfer mill: a tool line, no
//! finding) and a 20 degree chamfer (no stock tool from the top or the side: one finding). The
//! chamfer of `edge_round`, turned off its stock angle, checks the same rule on another part.

mod common;

use common::data;
use machinability::chamfers::{self, RULE};
use machinability::{Settings, analyze, reader};

fn edge_round() -> machinability::brep::Brep {
    reader::load(&data("parts/edge_round.brep.json")).expect("edge_round")
}

fn run(s: &Settings) -> machinability::Analysis {
    let b = reader::load(&data("parts/edge_chamfer.brep.json")).expect("edge_chamfer");
    analyze("edge_chamfer", &b, s).expect("analyze")
}

#[test]
fn a_stock_chamfer_is_a_tool_line_and_an_odd_one_a_finding() {
    for s in [Settings::default(), common::six_sides()] {
        let a = run(&s);
        // Only the 20 degree chamfer is a finding; neither chamfer is also an odd angle.
        let ids: Vec<&str> = a
            .report
            .findings
            .iter()
            .map(|f| f.rule_id.as_str())
            .collect();
        assert_eq!(ids, [RULE], "{:#?}", a.report.findings);
        let f = &a.report.findings[0];
        assert_eq!(f.severity, findings::Severity::Costly);
        assert!(
            f.what.contains("8.5 mm wide, 40.0 mm long, 20.0 deg to the face square to the tool, from the top: no stock chamfer tool"),
            "{}",
            f.what
        );
        assert_eq!(
            f.why.measured.as_deref(),
            Some("chamfer face 20.0 deg to the face square to the tool: a 140 deg included tool")
        );
        assert_eq!(
            f.why.limit.as_deref(),
            Some("a stock chamfer-tool angle: 60, 82, 90, 100, 120 deg included")
        );
        assert!(f.why.text.contains("sine vise or a tilting table"));
        // Its own fixes: a stock angle, a tilt, or 3D passes.
        let fixes: Vec<&str> = f.suggestions.iter().map(|g| g.fix.as_str()).collect();
        assert_eq!(fixes.len(), 3, "{fixes:#?}");
        assert!(fixes[0].contains("stock chamfer-tool angle"));
        assert!(fixes[1].starts_with("Tilt the part"));
        assert!(fixes[2].contains("3D finishing"));
        // The rule cites the chamfer-tool pages and the 3D finishing page.
        let src = f.why.source.document.as_deref().unwrap_or("");
        for page in ["120 degrees, p. 100", "deburring, pp. 18, 20", "p. 313"] {
            assert!(src.contains(page), "{page}: {src}");
        }

        // The 45 degree chamfer: one tool line, "90 deg chamfer mill, 1 pass".
        assert_eq!(a.tools.len(), 1, "{:#?}", a.tools);
        let t = &a.tools[0];
        assert_eq!(t.rule_id, RULE);
        assert!(
            t.text.starts_with(
                "90 deg chamfer mill from the top, 1 pass per edge: the chamfer on face"
            ),
            "{}",
            t.text
        );
        assert!(t.text.ends_with("4.2 mm wide, 40.0 mm long."), "{}", t.text);
        assert_ne!(t.faces, a.marks[0].faces, "two different chamfers");
    }
}

#[test]
fn the_stock_angles_and_the_angle_mapping() {
    // The included angle of the tool is 180 - 2 x the chamfer's angle to the face square to it.
    assert_eq!(chamfers::stock_angle(45.0), Some(90.0));
    assert_eq!(chamfers::stock_angle(49.0), Some(82.0));
    assert_eq!(chamfers::stock_angle(60.0), Some(60.0));
    // The 100 and 120 degree chamfer mills of the Shars catalogue p. 100.
    assert_eq!(chamfers::stock_angle(40.0), Some(100.0));
    // A 30 degree chamfer is stock from either side: a 120 degree tool square to the face it is
    // 30 degrees to, a 60 degree tool square to the other (60 degrees to it).
    assert_eq!(chamfers::stock_angle(30.0), Some(120.0));
    assert_eq!(chamfers::stock_angle(90.0 - 30.0), Some(60.0));
    // The test part's 20 degree chamfer is stock from neither: 140 and 40 degree tools.
    assert_eq!(chamfers::stock_angle(20.0), None);
    assert_eq!(chamfers::stock_angle(70.0), None);
    assert_eq!(chamfers::stock_angle(35.0), None, "no 110 degree tool");
    assert_eq!(
        chamfers::stock_angle(67.5),
        None,
        "the 45 degree double-angle cutters are arbor cutters, not shank tools"
    );
}

#[test]
fn the_page_text_and_markdown_show_the_tool_line() {
    let b = reader::load(&data("parts/edge_chamfer.brep.json")).expect("edge_chamfer");
    let a = analyze("edge_chamfer", &b, &Settings::default()).expect("analyze");
    let page = machinability::page::html(&b, &a);
    assert!(
        page.contains("<li>MACH-EDGE-CHAMFER: 90 deg chamfer mill from the top, 1 pass per edge"),
        "{page}"
    );
    // The sketch of the rule is built in and has no radius picture.
    let svg = machinability::pictures::sketch(RULE).expect("sketch");
    assert!(svg.contains("chamfer mill"), "{svg}");
    assert!(!svg.contains("radius"), "{svg}");
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", "--format", "markdown"])
        .arg(data("parts/edge_chamfer.brep.json"))
        .output()
        .expect("run machinability");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(
        out.contains("- Tool: MACH-EDGE-CHAMFER: 90 deg chamfer mill from the top"),
        "{out}"
    );
}

#[test]
fn a_chamfer_at_no_stock_angle_is_costly_and_not_also_an_odd_angle() {
    // Turned 10 degrees about Y: the chamfer face is 55 degrees from the top axis (a 70 degree
    // tool) and 35 from the side (a 110 degree tool): no stock chamfer tool.
    let (s, c) = (10f64.to_radians().sin(), 10f64.to_radians().cos());
    let turned = common::transform(
        &edge_round(),
        |v| [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]],
        false,
    );
    let a = analyze("turned", &turned, &common::six_sides()).expect("analyze");
    let all: Vec<_> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .collect();
    assert_eq!(all.len(), 1, "{all:#?}");
    assert!(a.tools.is_empty(), "{:#?}", a.tools);
    let chamfer = all[0];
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
    // The one setup of the plan is from the back: the side of the tool cuts every tilted wall there
    // (CamCraftLabs#1639).
    assert_eq!(a.setup_directions, ["back"]);
    let odd = |a: &machinability::Analysis| -> Vec<Vec<usize>> {
        let marks = a.marks.iter().filter(|m| m.rule_id == "MACH-ODD-ANGLE");
        marks.map(|m| m.faces.clone()).collect()
    };
    assert!(odd(&a).is_empty(), "{:?}", odd(&a));
    // From the top the other tilted faces are odd angles, and the chamfer is not also one.
    let a = analyze("turned", &turned, &Settings::default()).expect("analyze");
    let chamfer = a.marks.iter().find(|m| m.rule_id == RULE);
    let face = &chamfer.expect("chamfer mark").faces;
    assert!(!odd(&a).is_empty());
    for faces in odd(&a) {
        let same = faces.iter().all(|x| face.contains(x));
        assert!(!same, "the chamfer is also an odd angle: {faces:?}");
    }
}
