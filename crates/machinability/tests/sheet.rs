//! Bent sheet-metal parts (CamCraftLabs#314): the test part `sheet_bracket` (1.5 mm sheet, a
//! base flange, two edge flanges and a hem; tools/step-reader/make_parts_plain4.py) is found as
//! a sheet part with the process advice, its hem gap is a closed fold that no tool enters, most
//! of its block becomes chips, its flanges are thin walls, and it scores well under 20.

mod common;

use common::{data, six_sides};
use findings::{Finding, Severity};
use machinability::geom::Mesh;
use machinability::{Analysis, Settings, access, analyze, analyze_file, brep::Brep, page, sheet};

const ADVICE: &str = "This looks like a bent sheet-metal part. Make it from flat stock by cutting and bending, not by milling.";

fn bracket(s: &Settings) -> Analysis {
    analyze_file(&data("parts/sheet_bracket.brep.json"), s).expect("analyze")
}

fn load(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn of<'a>(a: &'a Analysis, rule: &str) -> Vec<&'a Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

#[test]
fn the_bracket_is_a_sheet_part_with_the_process_advice_and_scores_well_under_20() {
    for s in [Settings::default(), six_sides()] {
        let a = bracket(&s);
        let found = of(&a, "MACH-SHEET-PART");
        assert_eq!(found.len(), 1, "{:?}", a.report.findings);
        let f = found[0];
        assert!(f.severity <= Severity::Costly, "costly or worse");
        assert!(f.why.text.contains(ADVICE), "{}", f.why.text);
        assert!(f.what.contains("1.50 mm sheet with 2 bends"), "{}", f.what);
        assert!(
            a.verdict
                .ends_with("; better made another way: cut and bent from sheet"),
            "{}",
            a.verdict
        );
        assert!(a.score <= 10.0, "score {}", a.score);
    }
}

#[test]
fn the_sheet_is_found_with_its_thickness_and_bends() {
    let b = load("sheet_bracket");
    let mesh = Mesh::from_brep(&b);
    let acc = access::compute(&b, &mesh, &Settings::default());
    let sh = sheet::detect(&b, &mesh, &acc, sheet::SHEET_THIN).expect("a sheet part");
    assert!((sh.thickness - 1.5).abs() < 0.01, "{}", sh.thickness);
    assert!(sh.share > 0.9, "{}", sh.share);
    // the two bends of the base: R1.5 inside, R3 outside, on one axis
    assert_eq!(sh.bends.len(), 2, "{:?}", sh.bends);
    for &(inner, outer) in &sh.bends {
        assert_eq!(b.faces[inner].radius, Some(1.5));
        assert_eq!(b.faces[inner].concave, Some(true));
        assert_eq!(b.faces[outer].radius, Some(3.0));
        assert_eq!(b.faces[outer].concave, Some(false));
    }
}

#[test]
fn a_part_of_one_thickness_without_bends_or_a_whole_tube_is_no_sheet_part() {
    // thin_plate is a 2 mm plate (one thickness, no bend); thin_tube has a tube of 0.5 mm wall
    // that goes all the way round; edge_round has convex rounds only.
    for name in [
        "thin_plate",
        "thin_tube",
        "edge_round",
        "slot_plate",
        "clean",
    ] {
        let b = load(name);
        let mesh = Mesh::from_brep(&b);
        let acc = access::compute(&b, &mesh, &Settings::default());
        assert_eq!(
            sheet::detect(&b, &mesh, &acc, sheet::SHEET_THIN),
            None,
            "{name}"
        );
        let a = analyze(name, &b, &six_sides()).expect("analyze");
        assert!(of(&a, "MACH-SHEET-PART").is_empty(), "{name}");
        assert!(!a.verdict.contains("another way"), "{name}: {}", a.verdict);
    }
}

#[test]
fn the_hem_gap_is_a_closed_fold_that_will_fail_and_no_undercut() {
    for s in [Settings::default(), six_sides()] {
        let a = bracket(&s);
        let found = of(&a, "MACH-CLOSED-FOLD");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::WillFail);
        assert_eq!(
            found[0].why.measured.as_deref(),
            Some("gap 0.50 mm, 8.0 mm deep")
        );
        assert!(a.verdict.starts_with("impossible on 3-axis as designed"));
        // the mark: the two walls of the gap and the R0.25 fold
        let b = load("sheet_bracket");
        let m = a
            .marks
            .iter()
            .find(|m| m.rule_id == "MACH-CLOSED-FOLD")
            .expect("mark");
        let kinds: Vec<(&str, Option<f64>)> = m
            .faces
            .iter()
            .map(|&f| (b.faces[f].kind.as_str(), b.faces[f].radius))
            .collect();
        assert_eq!(
            kinds,
            [("plane", None), ("plane", None), ("cylinder", Some(0.25))]
        );
        let (n1, n2) = (b.faces[m.faces[0]].normal, b.faces[m.faces[1]].normal);
        assert!(
            (n1[0] + n2[0]).abs() < 1e-9 && n1[0].abs() > 0.999,
            "{n1:?} {n2:?}"
        );
        // the gap's faces are the fold's finding, not also an undercut
        assert!(
            of(&a, "MACH-UNDERCUT").is_empty(),
            "{:?}",
            of(&a, "MACH-UNDERCUT")
        );
    }
}

#[test]
fn a_gap_that_a_tool_fits_or_a_narrow_tool_reaches_is_no_closed_fold() {
    // a 0.4 mm tool fits the 0.5 mm gap
    let small_tool = Settings {
        tool_min_radius: 0.2,
        ..Settings::default()
    };
    assert!(of(&bracket(&small_tool), "MACH-CLOSED-FOLD").is_empty());
    // the gap is 8 mm deep, 16 times its width: a reach of 20 times would do
    let long_reach = Settings {
        max_depth_ratio: 20.0,
        ..Settings::default()
    };
    assert!(of(&bracket(&long_reach), "MACH-CLOSED-FOLD").is_empty());
    let b = load("sheet_bracket");
    assert_eq!(sheet::folds(&b, &Settings::default()).len(), 1);
}

/// The index of the bracket's fold face (the R0.25 concave cylinder).
fn fold_face(b: &Brep) -> usize {
    b.faces
        .iter()
        .position(|f| f.radius == Some(0.25))
        .expect("fold")
}

/// A CAD kernel may give the fold as two faces, each next to one wall: it is still one closed
/// fold, and both pieces are marked. The pieces' radii may differ by the rounding of a STEP
/// file's text (5e-6 mm), or by more (2e-4 mm): the same two walls still make it one gap.
#[test]
fn a_fold_split_in_two_faces_is_one_closed_fold() {
    for off in [0.0, 5e-6, 2e-4] {
        let (b, c, id) = split_fold(off);
        let folds = sheet::folds(&b, &Settings::default());
        assert_eq!(folds.len(), 1, "{off}: {folds:?}");
        assert!(
            folds[0].faces.contains(&c) && folds[0].faces.contains(&id),
            "{off}"
        );
        assert!((folds[0].gap - 0.5).abs() < 1e-9);
        // neither piece is left as an undercut
        let a = analyze("split", &b, &Settings::default()).expect("analyze");
        assert_eq!(of(&a, "MACH-CLOSED-FOLD").len(), 1, "{off}");
        assert!(
            of(&a, "MACH-UNDERCUT").is_empty(),
            "{off}: {:?}",
            of(&a, "MACH-UNDERCUT")
        );
    }
}

/// SolidCraft writes the round inside of the hem as two faces that meet at an edge: the part is the
/// same bent sheet, and the hem counts in the length of its flat piece (CamCraftLabs#1629): 93.06 mm
/// without it, its leg of 8 mm, and pi x (0.25 + 0.445 x 1.5).
#[test]
fn a_hem_in_two_faces_is_laid_flat_too() {
    let (mut split, c, id) = split_fold(0.0);
    let mut between = split.edges[0].clone();
    between.faces = vec![c, id];
    split.edges.push(between);
    // The hem is on the inside of the bracket: the unrolling may start on the outside.
    let mut outside = split.clone();
    let below = |f: &&mut machinability::brep::Face| f.kind == "plane" && f.normal[1] < -0.999;
    let base = outside.faces.iter_mut().filter(below);
    let base = base.max_by(|a, b| a.area.total_cmp(&b.area));
    base.expect("base").area += 0.01;
    for (what, b) in [
        ("one face", load("sheet_bracket")),
        ("two faces", split),
        ("from the outside", outside),
    ] {
        let a = analyze("hem", &b, &Settings::default()).expect("analyze");
        assert_eq!(of(&a, "MACH-SHEET-PART").len(), 1, "{what}");
        let bend = a.other_ways.iter().find(|w| w.id == "bend");
        let long = bend.and_then(|w| w.size).expect(what)[2];
        assert!((long - 103.94).abs() < 0.02, "{what}: {long}");
    }
}

/// The bracket with its fold split in two faces, the second with its radius larger by `off`:
/// the part, the first piece and the second.
fn split_fold(off: f64) -> (Brep, usize, usize) {
    let mut b = load("sheet_bracket");
    let c = fold_face(&b);
    let mut half = b.faces[c].clone();
    half.radius = half.radius.map(|r| r + off);
    let n = half.triangles.len() / 2;
    half.triangles = half.triangles.split_off(n);
    b.faces[c].triangles.truncate(n);
    half.area /= 2.0;
    b.faces[c].area /= 2.0;
    half.id = b.faces.len();
    // the edge to the -X facing wall (x = 18.5) now belongs to the new piece
    let wall = b
        .faces
        .iter()
        .position(|f| {
            f.kind == "plane" && f.normal[0] < -0.999 && f.origin.is_some_and(|o| o[0] > 18.4)
        })
        .expect("wall");
    for e in b.edges.iter_mut() {
        if e.faces.contains(&c) && e.faces.contains(&wall) {
            e.faces = vec![half.id, wall];
        }
    }
    let id = half.id;
    b.faces.push(half);
    (b, c, id)
}

/// With no edge between the fold and its walls (a sliver face between them), the walls are found
/// as the planes tangent to the fold where they touch it.
#[test]
fn a_fold_with_no_edge_to_its_walls_is_still_found() {
    let mut b = load("sheet_bracket");
    let c = fold_face(&b);
    b.edges.retain(|e| !e.faces.contains(&c));
    let folds = sheet::folds(&b, &Settings::default());
    assert_eq!(folds.len(), 1, "{folds:?}");
    assert!((folds[0].depth - 8.0).abs() < 1e-6, "{}", folds[0].depth);
}

#[test]
fn the_flanges_are_thin_tall_walls() {
    let b = load("sheet_bracket");
    for s in [Settings::default(), six_sides()] {
        let a = bracket(&s);
        // the x of each marked face that is upright and faces along X: a face of a flange
        let walls: Vec<f64> = a
            .marks
            .iter()
            .filter(|m| m.rule_id == "MACH-THIN-WALL")
            .flat_map(|m| m.faces.iter())
            .map(|&f| &b.faces[f])
            .filter(|f| f.normal[0].abs() > 0.999 && b.extent(f, [0.0, 1.0, 0.0]) > 20.0)
            .map(|f| b.centre(f)[0])
            .collect();
        // a finding on each edge flange (x near +20 and near -20)
        assert!(walls.iter().any(|&x| x > 18.0), "{walls:?}");
        assert!(walls.iter().any(|&x| x < -18.0), "{walls:?}");
        for f in of(&a, "MACH-THIN-WALL") {
            assert!(f.what.contains(" is 1.5"), "{}", f.what);
        }
    }
}

#[test]
fn most_of_the_bracket_block_becomes_chips() {
    let a = bracket(&Settings::default());
    let found = of(&a, "MACH-WASTE");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Costly);
    assert!(
        found[0]
            .what
            .starts_with("Most of the block becomes chips:"),
        "{}",
        found[0].what
    );
    assert_eq!(
        found[0].why.measured.as_deref(),
        Some("part 4711 mm3 of a 36000 mm3 block: 13.1%")
    );
}

/// MACH-WASTE is for any part: the clean block, given a volume of 10 % of its box, gets it; at
/// 15 % and more it does not.
#[test]
fn the_waste_ratio_applies_to_any_part() {
    let mut b = load("clean");
    let (lo, hi) = b.bbox();
    let block = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
    let rules = machinability::rules::rules().expect("rules");
    for (share, raised) in [(0.10, true), (0.149, true), (0.15, false), (0.8, false)] {
        b.volume = share * block;
        assert_eq!(
            machinability::checks::waste::check(&rules, &b).is_some(),
            raised,
            "{share}"
        );
    }
    b.volume = 0.1 * block;
    let a = analyze("clean", &b, &Settings::default()).expect("analyze");
    let found = of(&a, "MACH-WASTE");
    assert_eq!(found.len(), 1);
    assert!(
        found[0]
            .what
            .contains("keeps 10% of its stock block; 90% becomes chips")
    );
    assert!(of(&a, "MACH-SHEET-PART").is_empty());
}

#[test]
fn a_rule_table_without_the_sheet_cap_caps_nothing() {
    let json = r#"{ "weights": { "will_fail": 25, "costly": 8, "note": 2, "repeat_factor": 0.25, "repeat_cap": 2.0, "impossible_score_cap": 39 }, "rules": {} }"#;
    let r = machinability::rules::parse_rules(json).expect("parse");
    assert_eq!(r.weights.sheet_score_cap, 100.0);
    let shipped = machinability::rules::rules().expect("rules");
    assert_eq!(shipped.weights.sheet_score_cap, 10.0);
}

/// The command line and the static page show the new findings and the verdict.
#[test]
fn the_cli_and_the_page_show_the_sheet_findings() {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .arg("analyze")
        .arg(data("parts/sheet_bracket.brep.json"))
        .output()
        .expect("run");
    assert!(o.status.success());
    // The text report wraps its lines: compare with the runs of white space made one space.
    let text = String::from_utf8_lossy(&o.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for want in [
        "better made another way: cut and bent from sheet",
        "COSTLY Bent sheet-metal part the part is a 1.50 mm sheet with 2 bends",
        ADVICE,
        "CANNOT BE MADE Closed fold or hem that no tool can enter",
        "COSTLY Most of the block becomes chips the part keeps",
    ] {
        assert!(text.contains(want), "{want} not in:\n{text}");
    }
    let b = load("sheet_bracket");
    let a = analyze("sheet_bracket", &b, &Settings::default()).expect("analyze");
    let html = page::html(&b, &a);
    for want in [
        "better made another way: cut and bent from sheet",
        "Bent sheet-metal part",
        "Closed fold or hem that no tool can enter",
        "Most of the block becomes chips",
    ] {
        assert!(html.contains(want), "{want} not in the page");
    }
}
