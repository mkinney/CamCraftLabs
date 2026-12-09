//! The browser path (STEP read and meshed in Rust) gives the same findings as the command-line
//! path (the OpenCascade reader's stored output, `<part>.brep.json`) for every test part.

use machinability::brep::Brep;
use machinability::{Analysis, Settings, analyze};
use std::collections::BTreeMap;

const PARTS: [&str; 8] = [
    "clean",
    "sharp_corner",
    "undercut",
    "deep_slot",
    "thin_wall",
    "deep_hole",
    "odd_hole",
    "three_setups",
];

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
        a.setups, a.setup_directions, a.score, a.verdict
    )
}

#[test]
fn every_part_gives_the_same_findings_as_the_cli() {
    let s = Settings::default();
    let mut fails = Vec::new();
    for p in PARTS {
        let cli = Brep::from_json(&read(&format!("parts/{p}.brep.json"))).expect("brep json");
        let cli = analyze(p, &cli, &s).expect("cli analysis");
        let web = machinability_web::step::read(&read(&format!("parts/{p}.step")))
            .unwrap_or_else(|e| panic!("{p}: {e}"));
        let web = analyze(p, &web, &s).expect("web analysis");
        let (c, w) = (summary(&cli), summary(&web));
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

#[test]
fn the_reader_gives_the_same_faces_as_the_opencascade_reader() {
    for p in PARTS {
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
