//! The saved report of a check as one web page (CamCraftLabs#1415): the answer, the steps with why
//! and where, every finding with its faces and fix, the tips for the mold, the settings and the
//! version. The page's form is the `plugin-panel` crate's (page.rs there) and its content the shop
//! report of CamCraftLabs#574 with the steps of the tab Fix.
//! Provenance: our own wording, after the machinability plugin's page.

use crate::Checked;
use crate::steps::{Step, Steps};
use crate::text::{language, severity, t, tf, tn};
use findings::Severity;
use plugin_panel::page::{self, Block, Page, Part, Picture};
use plugin_panel::page_list::{Words, all, face_list, sections};

fn words() -> Words {
    Words {
        faces: t("page.faces"),
        more: t("page.faces.more"),
        no_faces: t("page.faces.none"),
        fix: t("page.fix"),
        not_safe: t("page.fix.not_safe"),
        not_offered: t("page.fix.none"),
        severity,
    }
}

/// The report of `c` as one HTML file.
pub fn html(c: &Checked) -> String {
    page::html(&page(c))
}

/// The page of `c`.
pub fn page(c: &Checked) -> Page {
    let (steps, report) = (&c.panel.steps, &c.report);
    let mut parts = vec![
        what_next(c, steps),
        all(report, t("page.all"), t("finding.none"), &words()),
        tips(c),
    ];
    parts.extend(sections(&report.sections));
    parts.extend(sections(&report.closing));
    let version = env!("CARGO_PKG_VERSION");
    let made = [
        ("plugin", &crate::manifest::NAME as &dyn std::fmt::Display),
        ("version", &version),
    ];
    Page {
        language: language().into(),
        title: tf(
            "page.title",
            &[("tool", &report.tool), ("part", &report.part)],
        ),
        answer: steps.top(),
        open: steps.open.clone(),
        verdict: report.verdict.clone(),
        picture: picture(c, steps),
        parts,
        settings: (t("page.settings").into(), report.settings.clone()),
        foot: vec![tf("page.made", &made), t("step.clean.own").into()],
    }
}

/// The part, with the faces of the first step in blue; none when the check has no STEP part.
fn picture(c: &Checked, steps: &Steps) -> Option<Picture> {
    let first = steps.list.first().map(|s| s.rule_id.as_str());
    let found = c.check.report.findings.iter();
    let faces: Vec<usize> = found
        .zip(&c.check.marks)
        .filter(|(f, m)| {
            f.severity != Severity::Note
                && Some(f.rule_id.as_str()) == first
                && m.rule_id == f.rule_id
        })
        .flat_map(|(_, m)| m.faces.iter().copied())
        .collect();
    let caption = if faces.is_empty() {
        t("page.picture")
    } else {
        t("page.picture.step")
    };
    let svg = machinability::partpicture::svg(c.brep.as_ref()?, &faces, caption)?;
    Some(Picture {
        svg,
        caption: caption.into(),
    })
}

fn what_next(c: &Checked, steps: &Steps) -> Part {
    // Without steps the page says what the tab Fix says; what is open stands in the answer.
    let said = if steps.list.is_empty() {
        let lines = steps.lines().into_iter().map(|(_, line)| line);
        lines.filter(|line| !steps.open.contains(line)).collect()
    } else {
        Vec::new()
    };
    let blocks = steps.list.iter().enumerate();
    Part {
        title: t("page.steps").into(),
        said,
        blocks: blocks.map(|(k, s)| block(c, k + 1, s)).collect(),
        list: Vec::new(),
    }
}

/// Step `k`: the sentences of the tab Fix, with the whole reason and every way to fix it.
fn block(c: &Checked, k: usize, s: &Step) -> Block {
    let bad = if s.to_fix {
        t("overview.must")
    } else {
        severity("costly")
    };
    let places = tn(("step.places.one", "step.places.other"), s.count, &[]);
    let mut lines = vec![
        tf("step.what", &[("title", &s.title), ("places", &places)]),
        tf("step.why", &[("why", &s.why)]),
        tf("step.where", &[("place", &place(c, s, &places))]),
    ];
    lines.extend(s.measured.clone());
    lines.extend(s.blocked.clone());
    // The line that sends the user back to the panel is for the panel.
    let ways = s.ways.iter().flat_map(|w| &w.text);
    lines.extend(ways.filter(|x| *x != t("step.then")).cloned());
    if s.ways.is_empty() {
        lines.push(t("step.no_button").into());
    }
    lines.push(tf("page.source", &[("source", &s.source)]));
    let title = [
        ("k", &k as &dyn std::fmt::Display),
        ("title", &s.title),
        ("bad", &bad),
    ];
    Block {
        head: tf("page.step", &title),
        must: s.to_fix,
        lines,
    }
}

/// Where a step is. A page has no tab All, so there the faces stand, or the number of `places`.
fn place(c: &Checked, s: &Step, places: &str) -> String {
    if s.place != t("step.place.all") {
        return s.place.clone();
    }
    let mut faces: Vec<String> = Vec::new();
    let of_step = |i: &&findings::ShopItem| i.rule_id == s.rule_id && i.severity != Severity::Note;
    for face in c.report.items.iter().filter(of_step).flat_map(|i| &i.faces) {
        if !faces.contains(face) {
            faces.push(face.clone());
        }
    }
    if faces.is_empty() {
        return places.to_string();
    }
    face_list(&faces, &words())
}

/// The hints of the check, numbered on from the findings as in the panel.
fn tips(c: &Checked) -> Part {
    let w = words();
    let first = c.check.report.findings.len();
    let hints = c.check.hints.iter().zip(&c.hint_rows).enumerate();
    let blocks = hints.map(|(n, (f, row))| {
        let mut lines = vec![f.what.clone()];
        if !row.faces.is_empty() {
            lines.push(tf("page.faces", &[("faces", &face_list(&row.faces, &w))]));
        }
        let advice = f.suggestions.first();
        lines.extend(advice.map(|s| tf("hint.advice", &[("fix", &s.fix)])));
        lines.push(tf("page.source", &[("source", &f.why.source.show())]));
        let word = severity(&plugin_panel::severity_id(&f.severity));
        Block {
            head: format!("{}. {word} · {}", first + n + 1, f.rule_id),
            must: false,
            lines,
        }
    });
    Part {
        title: t("page.tips").into(),
        blocks: blocks.collect(),
        ..Part::default()
    }
}
