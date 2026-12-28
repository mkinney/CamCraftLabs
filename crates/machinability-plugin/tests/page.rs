//! The saved report as one web page (CamCraftLabs#1415) on real parts: it has everything that the
//! Markdown report has, the steps with why and where, and names of the part and of the faces are
//! escaped.
//! Provenance: our own tests on our own parts.

use findings::Fix;
use machinability::Settings;
use machinability_plugin::page::{html, page};
use machinability_plugin::{REPORT_FILE, Rated, rate};
use plugin_panel::page::esc;

fn rated(name: &str) -> Rated {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    rate(&text, &Settings::default(), &["Body1".into()], &[]).expect("rate")
}

#[test]
fn the_page_has_all_that_the_report_has() {
    assert!(REPORT_FILE.ends_with(".html"));
    for name in ["slot_plate", "machinability_demo", "deep_hole", "clean"] {
        let r = rated(name);
        let out = html(&r);
        let has = |t: &str| assert!(out.contains(&esc(t)), "{name}: {t}");
        let report = &r.report;
        [&report.tool, &report.part, &report.verdict]
            .into_iter()
            .for_each(|t| has(t));
        for i in &report.items {
            has(&i.rule_id);
            has(&i.what);
            i.faces
                .iter()
                .take(findings::MAX_FACES)
                .for_each(|f| has(f));
            match &i.fix {
                Fix::Do(t) | Fix::NotSafe(t) => has(t),
                Fix::NotOffered => has("Fix: none offered"),
            }
        }
        for s in report.sections.iter().chain(&report.closing) {
            has(&s.title);
            s.lines.iter().for_each(|l| has(l));
        }
        for (k, v) in &report.settings {
            has(k);
            has(v);
        }
        for s in &r.model.steps.as_ref().expect("steps").list {
            [&s.title, &s.why, &s.source]
                .into_iter()
                .for_each(|t| has(t));
        }
        has(&format!("Machinability {}", env!("CARGO_PKG_VERSION")));
        // An address of a source is only text: nothing is loaded and nothing runs.
        for no in ["<script", "src=", "href=", "url(", "<link"] {
            assert!(!out.contains(no), "{name}: {no}");
        }
    }
}

#[test]
fn the_steps_stand_in_order_and_the_first_is_blue() {
    let r = rated("slot_plate");
    let p = page(&r);
    let steps = &p.parts[0].blocks;
    assert_eq!(
        steps.len(),
        r.model.steps.as_ref().expect("steps").list.len()
    );
    assert!(steps[0].head.starts_with("1. "), "{}", steps[0].head);
    for b in steps {
        for start in ["Why: ", "Where: ", "Source: "] {
            let found = b.lines.iter().any(|l| l.starts_with(start));
            assert!(found, "{start}: {b:?}");
        }
        // On paper nothing is blue, and there is no tab All.
        let panel_only = |l: &String| l.contains("tab All") || l.contains("blue");
        assert!(!b.lines.iter().any(panel_only), "{b:?}");
    }
    let picture = p.picture.expect("a picture");
    assert!(picture.svg.starts_with("<svg") && picture.caption.contains("step 1"));
}

#[test]
fn a_name_with_markup_is_text() {
    let mut r = rated("deep_hole");
    let bad = "<img src=x onerror=\"alert('1')\">&";
    r.report.part = bad.into();
    r.report.items[0].faces = vec![bad.into()];
    let out = html(&r);
    assert!(!out.contains("<img"), "{out}");
    assert!(out.contains(&format!("Machinability report: {}", esc(bad))));
    assert!(out.contains(&format!("Faces: {}", esc(bad))));
}

/// The texts of a page that the plugin writes, without the findings' own.
fn said(p: &plugin_panel::page::Page) -> Vec<String> {
    let parts = p.parts.iter();
    let lines = parts.flat_map(|x| x.said.iter().chain(x.blocks.iter().flat_map(|b| &b.lines)));
    lines.chain(&p.answer).chain(&p.open).cloned().collect()
}

#[test]
fn a_page_names_no_tab() {
    for name in ["clean", "slot_plate", "drafted_rib", "machinability_demo"] {
        let mut r = rated(name);
        let tab = |r: &Rated| said(&page(r)).into_iter().find(|t| t.contains("tab "));
        assert_eq!(tab(&r), None, "{name}");
        // The same part when something could not be checked.
        let steps = r.model.steps.as_mut().expect("steps");
        steps.list.clear();
        steps.notes = 1;
        steps.open = vec!["Not checked: the speed.".into()];
        assert_eq!(tab(&r), None, "{name}");
        let p = page(&r);
        assert_eq!(p.answer[1], "Here is why:");
        assert_eq!(
            p.parts[0].said,
            ["Good to know: notes in the list below (1)."]
        );
    }
}
