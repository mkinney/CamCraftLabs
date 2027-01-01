//! The browser path (STEP read and meshed in Rust) gives the same findings as the command-line
//! path (the stored reader output, `<part>.brep.json`) for every test part in `expected.json`.

use machinability::brep::Brep;
use machinability::{Analysis, Settings, analyze};
use std::collections::BTreeMap;

/// Every test part that `data/machinability/expected.json` names, sorted.
fn parts() -> Vec<String> {
    let exp: serde_json::Value =
        serde_json::from_str(&read("expected.json")).expect("expected.json parses");
    let mut names: Vec<String> = exp["parts"]
        .as_object()
        .expect("expected.json has parts")
        .keys()
        .cloned()
        .collect();
    names.sort();
    names
}

#[test]
fn the_part_list_is_every_test_part() {
    let names = parts();
    // The eight first parts and the two of the small-feature and thin round wall checks.
    for p in ["clean", "small_features", "thin_tube", "three_setups"] {
        assert!(names.iter().any(|n| n == p), "{p} missing from {names:?}");
    }
    assert!(names.len() >= 10, "{names:?}");
    for p in &names {
        for ext in ["step", "brep.json"] {
            let f = data(&format!("parts/{p}.{ext}"));
            assert!(std::path::Path::new(&f).is_file(), "{f} missing");
        }
    }
}

fn data(rel: &str) -> String {
    format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(data(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// What must be the same: each rule with its severity and count, the setups and the score.
fn summary(a: &Analysis) -> String {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for f in &a.report.findings {
        *by.entry(format!("{} {:?}", f.rule_id, f.severity))
            .or_default() += 1;
    }
    format!(
        "{by:?} setups {} {:?} score {:.1} {}",
        a.setups.unwrap_or_default(),
        a.setup_directions,
        a.score,
        a.verdict
    )
}

/// The six sides, as in expected.json (the default is top only since CamCraftLabs#261).
fn six_sides() -> Settings {
    Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

#[test]
fn every_part_gives_the_same_findings_as_the_cli() {
    let mut fails = Vec::new();
    for p in parts() {
        let p = p.as_str();
        // loft_overhang from the top only differs on face 7: see the test below.
        let s = if p == "loft_overhang" {
            six_sides()
        } else {
            Settings::default()
        };
        let cli = Brep::from_json(&read(&format!("parts/{p}.brep.json"))).expect("brep json");
        let cli = analyze(p, &cli, &s).expect("cli analysis");
        let web = machinability_web::step::read(&read(&format!("parts/{p}.step")))
            .unwrap_or_else(|e| panic!("{p}: {e}"));
        let web = analyze(p, &web, &s).expect("web analysis");
        let (mut c, mut w) = (summary(&cli), summary(&web));
        if p == "loft_overhang" {
            // Its setups differ by the coarse stored mesh of face 7 (the test below); the rest
            // must be the same.
            for t in [&mut c, &mut w] {
                *t = t.split(" setups ").next().unwrap_or_default().to_string()
                    + &t[t.find(" score ").unwrap_or(t.len())..];
            }
        }
        if c != w {
            fails.push(format!("{p}:\n  cli {c}\n  web {w}"));
        }
        let marks = |a: &Analysis| {
            a.marks
                .iter()
                .map(|m| (m.rule_id.clone(), m.faces.clone()))
                .collect::<Vec<_>>()
        };
        if marks(&cli) != marks(&web) {
            fails.push(format!(
                "{p}: marked faces\n  cli {:?}\n  web {:?}",
                marks(&cli),
                marks(&web)
            ));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// loft_overhang from the top only (CamCraftLabs#258, #261): face 7, the boss wall over the
/// straight side x = -10 of its foot, runs up to the D26 circle, whose leftmost point is at
/// x = -10 too, so the wall is upright or leans in and the top reaches all of it. The page's own
/// mesh says so. The stored OpenCascade mesh (`loft_overhang.brep.json`) is coarser: some of its
/// triangles on that face tilt down, and the CLI calls 14% of it unreachable. Every other finding
/// is the same. When the stored mesh is made again finer, this test fails and the part goes
/// back into the test above with the default settings.
#[test]
fn loft_overhang_from_the_top_differs_only_by_the_coarse_stored_mesh_of_face_7() {
    use machinability::{access, geom::Mesh};
    let s = Settings::default();
    let cli = Brep::from_json(&read("parts/loft_overhang.brep.json")).expect("brep json");
    let web = machinability_web::step::read(&read("parts/loft_overhang.step")).expect("read");
    let top_reach = |b: &Brep| access::compute(b, &Mesh::from_brep(b), &s).face_reach(7, 0);
    assert_eq!(top_reach(&web), 1.0);
    assert!(top_reach(&cli) < 0.9, "{}", top_reach(&cli));
    let marks = |b: &Brep| {
        let a = analyze("loft_overhang", b, &s).expect("analysis");
        a.marks
            .iter()
            .map(|m| (m.rule_id.clone(), m.faces.clone()))
            .collect::<Vec<_>>()
    };
    let mut cli_marks = marks(&cli);
    let face7 = ("MACH-UNDERCUT".to_string(), vec![7]);
    let n = cli_marks.len();
    cli_marks.retain(|m| *m != face7);
    assert_eq!(cli_marks.len(), n - 1, "the CLI marks face 7");
    assert_eq!(marks(&web), cli_marks);
}

/// With the six sides (CamCraftLabs#336) the same face 7 makes the one difference in the plan:
/// the page's mesh lets the top cut all of face 7, while the CLI's coarse stored mesh needs a left
/// setup for the part of it that tilts down (face 6 then goes with it). Findings and score are the
/// same (the test above compares them).
#[test]
fn loft_overhang_six_sides_plans_differ_only_by_the_left_setup_of_face_7() {
    let s = six_sides();
    let cli = Brep::from_json(&read("parts/loft_overhang.brep.json")).expect("brep json");
    let web = machinability_web::step::read(&read("parts/loft_overhang.step")).expect("read");
    let cli = analyze("loft_overhang", &cli, &s).expect("cli analysis");
    let web = analyze("loft_overhang", &web, &s).expect("web analysis");
    assert_eq!(web.setup_directions, ["top", "right", "back", "front"]);
    assert_eq!(
        cli.setup_directions,
        ["top", "right", "left", "back", "front"]
    );
    let cuts = |a: &Analysis, side: &str| {
        a.setup_plan
            .iter()
            .find(|p| p.side == side)
            .map(|p| p.faces.clone())
            .unwrap_or_default()
    };
    assert!(cuts(&web, "top").contains(&7));
    assert_eq!(cuts(&cli, "left"), [6, 7]);
    // The block top (face 0) is the top's in both.
    assert!(cuts(&web, "top").contains(&0) && cuts(&cli, "top").contains(&0));
}

/// CamCraftLabs#269: the answer of the page carries one card per finding, with the two pictures
/// and the sources split, so that the page can show them as images and links.
#[test]
fn the_answer_has_a_card_for_every_finding() {
    let step = read("parts/undercut.step");
    let r: serde_json::Value =
        serde_json::from_str(&machinability_web::analyze_json("undercut.step", &step, ""))
            .expect("json");
    assert_eq!(r["ok"], true, "{}", r["error"]);
    let findings = r["analysis"]["report"]["findings"]
        .as_array()
        .expect("findings");
    let cards = r["cards"].as_array().expect("cards");
    assert_eq!(cards.len(), findings.len());
    // A problem in several places is one card (CamCraftLabs#263): only its first finding has the
    // close-up, which shows the faces of all its places.
    let firsts: Vec<u64> = r["analysis"]["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .filter_map(|g| g["findings"][0].as_u64())
        .collect();
    assert!(
        firsts.len() < findings.len(),
        "the undercut faces are grouped"
    );
    for (i, (f, c)) in findings.iter().zip(cards).enumerate() {
        let title = c["title"].as_str().expect("title");
        assert!(f["what"].as_str().expect("what").starts_with(title));
        let closeup = c["closeup"].as_str().expect("closeup");
        if firsts.contains(&(i as u64)) {
            assert!(closeup.starts_with("<svg"), "{i}");
        } else {
            assert_eq!(closeup, "", "{i}");
        }
        // The rule's sketch once on the page: on its first finding only (CamCraftLabs#426).
        let first = findings[..i].iter().all(|g| g["rule_id"] != f["rule_id"]);
        let sketch = c["sketch"].as_str().expect("sketch");
        assert_eq!(sketch.starts_with("<svg"), first, "{i}");
        assert_eq!(sketch.is_empty(), !first, "{i}");
        let urls: Vec<&str> = c["sources"]
            .as_array()
            .expect("sources")
            .iter()
            .filter_map(|s| s["url"].as_str())
            .collect();
        assert!(!urls.is_empty() && urls.iter().all(|u| u.starts_with("https://")));
    }
}

/// CamCraftLabs#314: the page's answer for the bent sheet bracket carries the sheet-part, closed
/// fold and waste findings, each with its card and sketch, and the verdict says it is better
/// made another way.
#[test]
fn the_page_shows_the_sheet_bracket_findings() {
    let step = read("parts/sheet_bracket.step");
    let r: serde_json::Value = serde_json::from_str(&machinability_web::analyze_json(
        "sheet_bracket.step",
        &step,
        "",
    ))
    .expect("json");
    assert_eq!(r["ok"], true, "{}", r["error"]);
    let a = &r["analysis"];
    let verdict = a["verdict"].as_str().expect("verdict");
    assert!(
        verdict.ends_with("better made another way: cut and bent from sheet"),
        "{verdict}"
    );
    assert!(a["score"].as_f64().expect("score") <= 10.0);
    let findings = a["report"]["findings"].as_array().expect("findings");
    let cards = r["cards"].as_array().expect("cards");
    for rule in ["MACH-SHEET-PART", "MACH-CLOSED-FOLD", "MACH-WASTE"] {
        let i = findings
            .iter()
            .position(|f| f["rule_id"] == rule)
            .unwrap_or_else(|| panic!("{rule} missing"));
        assert!(
            cards[i]["sketch"]
                .as_str()
                .expect("sketch")
                .starts_with("<svg"),
            "{rule}"
        );
    }
    let sheet = findings
        .iter()
        .find(|f| f["rule_id"] == "MACH-SHEET-PART")
        .expect("sheet finding");
    assert!(
        sheet["why"]["text"]
            .as_str()
            .expect("why")
            .contains("Make it from flat stock by cutting and bending, not by milling.")
    );
}

#[test]
fn the_reader_gives_the_same_faces_as_the_opencascade_reader() {
    for p in parts() {
        let p = p.as_str();
        let cli = Brep::from_json(&read(&format!("parts/{p}.brep.json"))).expect("brep json");
        let web = machinability_web::step::read(&read(&format!("parts/{p}.step"))).expect("read");
        assert_eq!(web.faces.len(), cli.faces.len(), "{p}: faces");
        assert_eq!(web.edges.len(), cli.edges.len(), "{p}: edges");
        assert!(
            (web.volume - cli.volume).abs() < 0.01 * cli.volume,
            "{p}: volume {} vs {}",
            web.volume,
            cli.volume
        );
        for (w, c) in web.faces.iter().zip(&cli.faces) {
            assert_eq!(w.kind, c.kind, "{p} face {}", c.id);
            assert!(
                (w.area - c.area).abs() <= 0.002 * c.area + 1e-6,
                "{p} face {}: area {} vs {}",
                c.id,
                w.area,
                c.area
            );
            assert_eq!(w.concave, c.concave, "{p} face {}: concave", c.id);
            if c.kind == "plane" {
                let d: f64 = (0..3).map(|k| (w.normal[k] - c.normal[k]).abs()).sum();
                assert!(
                    d < 1e-6,
                    "{p} face {}: normal {:?} vs {:?}",
                    c.id,
                    w.normal,
                    c.normal
                );
            }
            if let (Some(wr), Some(cr)) = (w.radius, c.radius) {
                assert!((wr - cr).abs() < 1e-6, "{p} face {}: radius", c.id);
            }
        }
    }
}
