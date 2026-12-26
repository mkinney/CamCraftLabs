//! The saved report as one web page (CamCraftLabs#1415) on real parts: it has everything that the
//! Markdown report has, the steps with why and where, the tips, and names of the part and of the
//! faces are escaped.
//! Provenance: our own tests on our own parts.

use findings::Fix;
use moldability_plugin::page::{html, page};
use moldability_plugin::{Checked, REPORT_FILE, check, options};
use plugin_panel::page::esc;
use serde_json::json;

fn checked(name: &str) -> Checked {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&json!({})).expect("settings");
    check(&text, &s, &["Body1".into()], &[]).expect("check")
}

#[test]
fn the_page_has_all_that_the_report_has() {
    assert!(REPORT_FILE.ends_with(".html"));
    for name in ["wall", "boss", "undercut", "clean"] {
        let c = checked(name);
        let out = html(&c);
        let has = |t: &str| assert!(out.contains(&esc(t)), "{name}: {t}");
        let r = &c.report;
        [&r.tool, &r.part, &r.verdict]
            .into_iter()
            .for_each(|t| has(t));
        for i in &r.items {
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
        for s in r.sections.iter().chain(&r.closing) {
            has(&s.title);
            s.lines.iter().for_each(|l| has(l));
        }
        for (k, v) in &r.settings {
            has(k);
            has(v);
        }
        for s in &c.panel.steps.list {
            [&s.title, &s.why, &s.source]
                .into_iter()
                .for_each(|t| has(t));
        }
        for h in &c.check.hints {
            has(&h.what);
            h.suggestions.iter().take(1).for_each(|s| has(&s.fix));
        }
        c.panel.steps.top().iter().for_each(|t| has(t));
        has(&format!("Moldability {}", env!("CARGO_PKG_VERSION")));
        // An address of a source is only text: nothing is loaded and nothing runs.
        for no in ["<script", "src=", "href=", "url(", "<link"] {
            assert!(!out.contains(no), "{name}: {no}");
        }
    }
}

#[test]
fn the_steps_stand_in_order_and_the_first_is_blue() {
    let c = checked("wall");
    let p = page(&c);
    let steps = &p.parts[0].blocks;
    assert_eq!(steps.len(), c.panel.steps.list.len());
    let head = &steps[0].head;
    assert!(
        head.starts_with("1. ") && head.ends_with("(Must fix)"),
        "{head}"
    );
    assert!(steps[0].must);
    for b in steps {
        for start in ["What: ", "Why: ", "Where: ", "Source: "] {
            let found = b.lines.iter().any(|l| l.starts_with(start));
            assert!(found, "{start}: {b:?}");
        }
        assert!(b.lines.iter().all(|l| l != "Then press Check part."));
        assert!(b.lines.iter().all(|l| !l.contains("see the tab All")));
    }
    let picture = p.picture.expect("a picture");
    assert!(picture.svg.starts_with("<svg") && picture.caption.contains("step 1"));
}

#[test]
fn a_name_with_markup_is_text() {
    let mut c = checked("undercut");
    let bad = "<img src=x onerror=\"alert('1')\">&";
    c.report.part = bad.into();
    c.report.items[0].faces = vec![bad.into()];
    let out = html(&c);
    assert!(!out.contains("<img"), "{out}");
    assert!(out.contains(&format!("Moldability report: {}", esc(bad))));
    assert!(out.contains(&format!("Faces: {}", esc(bad))));
}
