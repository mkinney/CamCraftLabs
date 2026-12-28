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
        for start in ["Why: ", "Where: ", "Source: "] {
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

/// The texts of a page that the plugin writes, without the findings' own.
fn said(p: &plugin_panel::page::Page) -> Vec<String> {
    let parts = p.parts.iter();
    let lines = parts.flat_map(|x| x.said.iter().chain(x.blocks.iter().flat_map(|b| &b.lines)));
    lines.chain(&p.answer).chain(&p.open).cloned().collect()
}

#[test]
fn a_page_names_no_tab() {
    for name in ["wall", "boss", "undercut", "clean"] {
        let mut c = checked(name);
        let tab = |c: &Checked| said(&page(c)).into_iter().find(|t| t.contains("tab "));
        assert_eq!(tab(&c), None, "{name}");
        // The same part without steps, and when something could not be checked.
        c.panel.steps.list.clear();
        (c.panel.steps.notes, c.panel.steps.tips) = (1, 2);
        let after = page(&c).parts[0].said.clone();
        assert_eq!(tab(&c), None, "{name}");
        assert_eq!(
            after[after.len() - 2..],
            [
                "Good to know: notes in the list below (1).",
                "Tips for the mold are below (2)."
            ]
        );
        c.panel.steps.open = vec!["Not checked: the flow.".into()];
        assert_eq!(tab(&c), None, "{name}");
        assert_eq!(page(&c).answer[1], "Here is why:");
    }
}

/// The steps' blue, as the picture has it: the darkest shade of a grey face is lighter than it.
fn has_blue(svg: &str) -> bool {
    let fills = svg.split("fill=\"#").skip(1).filter_map(|s| s.get(..6));
    let part = |c: &str, k: usize| u8::from_str_radix(&c[k..k + 2], 16).expect("hex");
    let mut colours = fills.map(|c| (part(c, 0), part(c, 4)));
    colours.any(|(red, blue)| u32::from(blue) > 2 * u32::from(red))
}

/// The seven parts of the review of CamCraftLabs#1418 whose first step no usual view shows, and
/// some whose first step it does.
#[test]
fn the_picture_says_blue_only_when_it_is() {
    let dir = format!("{}/../../data/mold/test-parts", env!("CARGO_MANIFEST_DIR"));
    let s = options::settings(&json!({})).expect("settings");
    for name in [
        "hinge_sharp",
        "hinge_short",
        "snap_root_ok",
        "snap_root_sharp",
        "snap_root_sink",
        "snap_root_thick",
        "snap_root_tight",
    ] {
        let path = format!("{dir}/{name}.step");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let c = check(&text, &s, &["Body1".into()], &[]).expect("check");
        let p = page(&c).picture.expect("a picture");
        println!("{name}: {}", p.caption);
        assert!(p.caption.contains("blue"), "{name}: a view shows it");
        assert!(has_blue(&p.svg), "{name}");
        assert!(p.svg.contains(&esc(&p.caption)), "the label is the caption");
    }
    for name in ["wall", "boss", "undercut", "clean"] {
        let p = page(&checked(name)).picture.expect("a picture");
        assert_eq!(has_blue(&p.svg), p.caption.contains("blue"), "{name}");
    }
}
