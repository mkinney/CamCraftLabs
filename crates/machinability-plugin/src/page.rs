//! The saved report of a rating as one web page (CamCraftLabs#1415): the answer, the steps with why
//! and where, every finding with its faces and fix, the ways to hold, the taps, the questions, the
//! settings and the version. The page's form is the `plugin-panel` crate's (page.rs there) and its
//! content the shop report of CamCraftLabs#574 with the steps of the tab Fix.
//! Provenance: our own wording.

use crate::Rated;
use crate::overview::names_a_place;
use crate::steps::{self, Step, Steps};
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

/// The report of `rated` as one HTML file.
pub fn html(rated: &Rated) -> String {
    page::html(&page(rated))
}

/// The page of `rated`.
pub fn page(rated: &Rated) -> Page {
    let none = Steps::default();
    let steps = rated.model.steps.as_ref().unwrap_or(&none);
    let report = &rated.report;
    let mut parts = vec![
        what_next(rated, steps),
        all(report, t("page.all"), crate::clean::none_found(), &words()),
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
        answer: steps::top(&rated.model),
        open: steps.open.clone(),
        verdict: report.verdict.clone(),
        picture: picture(rated, steps),
        parts,
        settings: (t("page.settings").into(), report.settings.clone()),
        foot: vec![tf("page.made", &made), t("step.clean.own").into()],
    }
}

/// The part, with the faces of the first step in blue.
fn picture(rated: &Rated, steps: &Steps) -> Option<Picture> {
    let first = steps.list.first().map(|s| s.rule_id.as_str());
    let found = rated.analysis.report.findings.iter();
    let faces: Vec<usize> = found
        .zip(&rated.analysis.marks)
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
    let svg = machinability::partpicture::svg(&rated.brep, &faces, caption)?;
    Some(Picture {
        svg,
        caption: caption.into(),
    })
}

fn what_next(rated: &Rated, steps: &Steps) -> Part {
    let blocks = steps.list.iter().enumerate();
    // Without steps the page says what the tab Fix says; what is open stands in the answer.
    let said = if steps.list.is_empty() {
        let lines = steps::lines(steps, rated.model.checks.len()).into_iter();
        let lines = lines.map(|(_, line)| line);
        lines.filter(|line| !steps.open.contains(line)).collect()
    } else {
        Vec::new()
    };
    Part {
        title: t("page.steps").into(),
        said,
        blocks: blocks.map(|(k, s)| block(rated, k + 1, s)).collect(),
        list: Vec::new(),
    }
}

/// Step `k`: the sentences of the tab Fix, with the whole reason and every way to fix it.
fn block(rated: &Rated, k: usize, s: &Step) -> Block {
    let bad = if s.to_fix {
        t("overview.must")
    } else {
        severity("costly")
    };
    let places = tn(("row.places.one", "row.places.other"), s.count, &[]);
    let mut lines = vec![
        tf("step.what", &[("title", &s.title), ("places", &places)]),
        tf("step.why", &[("why", &s.why)]),
        tf("step.where", &[("place", &place(rated, s))]),
    ];
    lines.extend(s.measured.clone());
    lines.extend(s.ways.iter().flat_map(|w| w.text.clone()));
    if s.ways.is_empty() {
        lines.push(s.blocked.clone().unwrap_or(t("step.no_button").into()));
    }
    let by_hand = s.by_hand.iter();
    lines.extend(by_hand.map(|fix| tf("step.by_hand", &[("fix", fix)])));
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

/// Where a step is. On paper nothing is blue and there is no tab All, so there the faces stand.
fn place(rated: &Rated, s: &Step) -> String {
    if names_a_place(&s.place) {
        return s.place.clone();
    }
    let mut faces: Vec<String> = Vec::new();
    let of_step = |i: &&findings::ShopItem| i.rule_id == s.rule_id && i.severity != Severity::Note;
    for face in rated
        .report
        .items
        .iter()
        .filter(of_step)
        .flat_map(|i| &i.faces)
    {
        if !faces.contains(face) {
            faces.push(face.clone());
        }
    }
    if faces.is_empty() {
        return tn(("row.places.one", "row.places.other"), s.count, &[]);
    }
    face_list(&faces, &words())
}
