//! MACH-SHEET-HOLE (CamCraftLabs#641) on the browser path: the STEP files of the sheet-metal test
//! parts, read and meshed in Rust, give the findings of the stored reader output, value for value.

use machinability::brep::Brep;
use machinability::{Settings, analyze};

fn read(rel: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/parts/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn whats(b: &Brep) -> Vec<String> {
    let a = analyze("part", b, &Settings::default()).expect("analyze");
    let all = a.report.findings.into_iter();
    let mut out: Vec<String> = all
        .filter(|f| f.rule_id == "MACH-SHEET-HOLE")
        .map(|f| f.what)
        .collect();
    out.sort();
    out
}

#[test]
fn the_step_files_give_the_findings_of_the_stored_parts() {
    for (name, n) in [
        ("sheet_holes_ok", 0),
        ("sheet_holes_bad", 6),
        ("sheet_holes_channel", 4),
        ("sheet_bracket", 1),
    ] {
        let stored = Brep::from_json(&read(&format!("{name}.brep.json"))).expect("brep json");
        let web = machinability_web::step::read(&read(&format!("{name}.step"))).expect("read");
        assert_eq!(web.faces.len(), stored.faces.len(), "{name}: faces");
        assert_eq!(web.edges.len(), stored.edges.len(), "{name}: edges");
        assert!(
            (web.volume - stored.volume).abs() < 0.01 * stored.volume,
            "{name}: volume {} vs {}",
            web.volume,
            stored.volume
        );
        let want = whats(&stored);
        assert_eq!(want.len(), n, "{name}: {want:?}");
        assert_eq!(whats(&web), want, "{name}");
    }
}
