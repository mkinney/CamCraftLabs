//! What the saved page (page.rs, CamCraftLabs#1415) takes from the shop report: each finding with
//! its severity, rule, faces and fix, the named blocks and the settings. The words are the
//! plugin's own, from its catalog.
//! Provenance: our own layout; the shop report is the `findings` crate's.

use crate::page::{Block, Part};
use crate::text::fill;
use findings::{Fix, MAX_FACES, Section, Severity, ShopItem, ShopReport};

/// The texts of a finding, with their placeholders.
#[derive(Debug, Clone, Copy)]
pub struct Words {
    /// `{faces}`.
    pub faces: &'static str,
    /// `{faces}` and `{n}`: the first faces, and how many more there are.
    pub more: &'static str,
    /// No face has a name.
    pub no_faces: &'static str,
    /// `{fix}`.
    pub fix: &'static str,
    /// `{why}`.
    pub not_safe: &'static str,
    pub not_offered: &'static str,
    /// The word for a severity id (`will_fail`).
    pub severity: fn(&str) -> &'static str,
}

/// The names of `faces`, at most [`MAX_FACES`], and how many more there are.
pub fn face_list(faces: &[String], w: &Words) -> String {
    let shown = faces.iter().take(MAX_FACES);
    let shown = shown.map(String::as_str).collect::<Vec<_>>().join(", ");
    match faces.len().saturating_sub(MAX_FACES) {
        0 => shown,
        n => fill(w.more, &[("faces", &shown), ("n", &n)]),
    }
}

fn block(k: usize, i: &ShopItem, w: &Words) -> Block {
    let word = (w.severity)(&crate::severity_id(&i.severity));
    let faces = if i.faces.is_empty() {
        w.no_faces.to_string()
    } else {
        fill(w.faces, &[("faces", &face_list(&i.faces, w))])
    };
    let fix = match &i.fix {
        Fix::Do(fix) => fill(w.fix, &[("fix", fix)]),
        Fix::NotSafe(why) => fill(w.not_safe, &[("why", why)]),
        Fix::NotOffered => w.not_offered.to_string(),
    };
    Block {
        head: format!("{k}. {word} · {}", i.rule_id),
        must: matches!(i.severity, Severity::Unsafe | Severity::WillFail),
        lines: vec![i.what.clone(), faces, fix],
    }
}

/// Every finding of the report, the most serious first, numbered from 1; `none` when it has none.
pub fn all(report: &ShopReport, title: &str, none: &str, w: &Words) -> Part {
    let sorted = report.sorted();
    let blocks = sorted.iter().enumerate().map(|(k, i)| block(k + 1, i, w));
    Part {
        title: title.into(),
        said: sorted
            .is_empty()
            .then(|| none.to_string())
            .into_iter()
            .collect(),
        blocks: blocks.collect(),
        list: Vec::new(),
    }
}

/// The named blocks of the report, each a list.
pub fn sections(of: &[Section]) -> impl Iterator<Item = Part> + '_ {
    of.iter().map(|s| Part {
        title: s.title.clone(),
        list: s.lines.clone(),
        ..Part::default()
    })
}
