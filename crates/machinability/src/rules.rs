//! The rule table (data/machinability/rules.json, and one file per rule in rules/,
//! CamCraftLabs#695) and the builder of findings in the shared form (CamCraftLabs#34). Provenance: our own rule texts; sources are named in the data.

use crate::geom::V;
use crate::text::{t, tr};
use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use serde::Deserialize;
use std::collections::BTreeMap;

const RULES_JSON: &str = include_str!("../../../data/machinability/rules.json");

#[derive(Debug, Deserialize)]
pub struct Weights {
    pub will_fail: f64,
    pub costly: f64,
    pub note: f64,
    /// Share of the weight that each further problem of one rule (another value) costs.
    pub repeat_factor: f64,
    /// Total of one rule, in weights.
    pub repeat_cap: f64,
    /// Share of the weight that each further place of one problem costs (CamCraftLabs#263);
    /// a table without it gives the places of one problem no weight.
    #[serde(default)]
    pub place_factor: f64,
    /// Most that the further places of one problem cost together, in weights.
    #[serde(default)]
    pub place_cap: f64,
    pub impossible_score_cap: f64,
    /// The highest score of a bent sheet part (MACH-SHEET-PART, CamCraftLabs#314): it is better
    /// made another way. A table without it caps nothing.
    #[serde(default = "no_cap")]
    pub sheet_score_cap: f64,
    /// The score factor of a material rated 0 % of B1112 (material.rs); 1 at 100 % and more.
    /// A table without it gives the material no weight (factor 1).
    #[serde(default = "no_material_weight")]
    pub material_floor: f64,
}

fn no_material_weight() -> f64 {
    1.0
}

fn no_cap() -> f64 {
    100.0
}

#[derive(Debug, Deserialize)]
pub struct RuleSuggestion {
    pub fix: String,
    pub trade_off: String,
    /// The sources of the rule that support this fix: each is the start of one entry of the
    /// rule's `source` (CamCraftLabs#274). Empty: the rule's sources as a whole.
    #[serde(default)]
    pub cites: Vec<String>,
    /// A condition the check must find for this finding (one of [`CONDITIONS`]); without it
    /// the fix is left out of the finding. None: the fix is always offered.
    #[serde(default)]
    pub when: Option<String>,
}

/// The conditions a fix may wait for, and the check that sets each.
/// `through_hole`: holes.rs, a flat-bottomed blind hole whose floor is thin and comes out
/// square on an outside face (CamCraftLabs#274).
/// `hard_edge`, `hard_blind`, `hard_section`: harden.rs, the cause of a MACH-HARDEN finding
/// (CamCraftLabs#617).
/// `sheet_...`: sheet_holes.rs, which of the problems of MACH-SHEET-HOLE the finding is
/// (CamCraftLabs#641).
pub const CONDITIONS: &[&str] = &[
    THROUGH_HOLE,
    HARD_EDGE,
    HARD_BLIND,
    HARD_SECTION,
    SHEET_SMALL,
    SHEET_SMALL_2T,
    SHEET_CLOSE,
    SHEET_BEND,
    SHEET_TAB,
    SHEET_CORNER,
];
pub const THROUGH_HOLE: &str = "through_hole";
pub const HARD_EDGE: &str = "hard_edge";
pub const HARD_BLIND: &str = "hard_blind";
pub const HARD_SECTION: &str = "hard_section";
/// A hole smaller than the sheet is thick; `_2t`: than 2 t, in a material whose `pierce_k` is 2.
pub const SHEET_SMALL: &str = "sheet_small_hole";
pub const SHEET_SMALL_2T: &str = "sheet_small_hole_2t";
/// A hole too close to another hole or to a cut edge.
pub const SHEET_CLOSE: &str = "sheet_close_hole";
/// A hole too close to a bend.
pub const SHEET_BEND: &str = "sheet_hole_at_bend";
/// A tab or web that is too narrow.
pub const SHEET_TAB: &str = "sheet_narrow_tab";
/// A corner of the blank with too small a radius.
pub const SHEET_CORNER: &str = "sheet_sharp_corner";

#[derive(Debug, Deserialize)]
pub struct Rule {
    pub severity: Severity,
    pub title: String,
    pub why: String,
    /// One book or more, separated by `"; "`.
    pub source: String,
    pub source_checked: bool,
    /// The page of each book in `source`, in the same order, as printed in the book
    /// (for example `"312"` or `"5.47"`). Empty until the pages are checked.
    #[serde(default)]
    pub pages: Vec<String>,
    pub suggestions: Vec<RuleSuggestion>,
    /// The file in crates/machinability/tests that seeds the rule with a setting; none when a
    /// part of expected.json fires it.
    #[serde(default)]
    pub seeded_by: Option<String>,
    /// Why the pages of a rule that is not `source_checked` are still to be read.
    #[serde(default)]
    pub pages_open: Option<String>,
}

/// A source of this form is our own rule and cites no book (a word of the data, not a text).
const OWN_RULE: &str = "Own rule";

/// A web source names its URL; its `pages` entry is the section heading and the date it was read.
pub fn is_web(source: &str) -> bool {
    source.contains("https://") || source.contains("http://")
}

impl Rule {
    fn books(&self) -> Vec<&str> {
        self.source.split("; ").map(str::trim).collect()
    }

    fn is_own(&self) -> bool {
        self.source.starts_with(OWN_RULE)
    }

    /// The source as shown in a finding: the books with their pages once checked,
    /// else the books with "(page not yet checked)".
    pub fn document(&self) -> String {
        if !self.source_checked {
            return tr!("source.unchecked", source = self.source);
        }
        if self.is_own() || self.pages.len() != self.books().len() {
            return self.source.clone();
        }
        self.books()
            .iter()
            .zip(&self.pages)
            .map(|(book, page)| {
                let page = page.trim();
                if is_web(book) {
                    // a web page has no printed page: its entry is the section heading and the date read
                    return format!("{book}, {page}");
                }
                let id = if page.contains(['-', ',']) {
                    "source.pages"
                } else {
                    "source.page"
                };
                tr!(id, book = book, page = page)
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// The page as a number, when the rule cites one book and its page is checked and plain.
    pub fn page(&self) -> Option<u32> {
        match (self.source_checked, self.pages.as_slice()) {
            (true, [one]) if self.books().len() == 1 => one.trim().parse().ok(),
            _ => None,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Rules {
    pub weights: Weights,
    /// Empty in rules.json: each rule is its own file.
    #[serde(default)]
    pub rules: BTreeMap<String, Rule>,
}

pub fn rules() -> Result<Rules, String> {
    let mut r = parse_rules(RULES_JSON)?;
    fill(t("data.rules"), &mut r.rules, crate::collected::RULES)?;
    Ok(r)
}

/// Reads the entries of a table that has one file per entry, (id, JSON) each. An entry left in
/// the table's own file is an error: it would hide or double the entry's file.
pub fn fill<T: serde::de::DeserializeOwned>(
    what: &str,
    table: &mut BTreeMap<String, T>,
    files: &[(&str, &str)],
) -> Result<(), String> {
    if let Some(id) = table.keys().next() {
        return Err(tr!("data.own_file", table = what, id = id));
    }
    for (id, json) in files {
        let entry = serde_json::from_str(json)
            .map_err(|e| tr!("data.file", table = what, id = id, error = e))?;
        table.insert((*id).to_string(), entry);
    }
    Ok(())
}

pub fn parse_rules(json: &str) -> Result<Rules, String> {
    serde_json::from_str(json).map_err(|e| tr!("data.rules_json", error = e))
}

/// Problems with the sources of a rule table (CamCraftLabs#97 item 5): a rule marked
/// `source_checked` must give one page for each book it names, and a page list must
/// line up with the books. Our own rules cite no book and need no page.
pub fn check_sources(rules: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    for (id, r) in &rules.rules {
        // First, so an own rule's fixes are checked too: a typo in `when` would hide the fix.
        out.extend(check_fixes(id, r));
        if r.source.trim().is_empty() {
            out.push(tr!("rule.check.no_source", id = id));
            continue;
        }
        if r.is_own() {
            if !r.pages.is_empty() {
                out.push(tr!("rule.check.own_pages", id = id));
            }
            continue;
        }
        let books = r.books().len();
        if r.pages.iter().any(|p| p.trim().is_empty()) {
            out.push(tr!("rule.check.empty_page", id = id));
        }
        if r.source_checked && r.pages.len() != books {
            out.push(tr!(
                "rule.check.checked_pages",
                id = id,
                pages = r.pages.len(),
                books = books,
            ));
        } else if !r.pages.is_empty() && r.pages.len() != books {
            out.push(tr!(
                "rule.check.pages",
                id = id,
                pages = r.pages.len(),
                books = books,
            ));
        }
    }
    out
}

/// The fixes of a rule: each `cites` entry names exactly one of the rule's sources, and each
/// `when` is a known condition (CamCraftLabs#274).
fn check_fixes(id: &str, r: &Rule) -> Vec<String> {
    let mut out = Vec::new();
    let books = r.books();
    for (i, g) in r.suggestions.iter().enumerate() {
        let n = i + 1;
        for c in &g.cites {
            let matches = books
                .iter()
                .filter(|b| !c.trim().is_empty() && b.starts_with(c.as_str()))
                .count();
            if matches != 1 {
                out.push(tr!(
                    "rule.check.cites",
                    id = id,
                    n = n,
                    cited = c,
                    matches = matches,
                ));
            }
        }
        if let Some(w) = &g.when
            && !CONDITIONS.contains(&w.as_str())
        {
            out.push(tr!("rule.check.when", id = id, n = n, condition = w));
        }
    }
    out
}

/// The rules that cite a book (not our own rules).
pub fn book_rules(rules: &Rules) -> Vec<&str> {
    rules
        .rules
        .iter()
        .filter(|(_, r)| !r.is_own())
        .map(|(id, _)| id.as_str())
        .collect()
}

/// A finding with the faces and the point that the picture marks.
#[derive(Debug, Clone)]
pub struct Hit {
    pub finding: Finding,
    pub faces: Vec<usize>,
    pub at: V,
    /// Points off of this finding when the rule grades them (MACH-NEAR-TRAVEL); None: the
    /// weight of its severity.
    pub points: Option<f64>,
}

pub struct HitSpec<'a> {
    pub rule: &'a str,
    pub severity: Option<Severity>,
    pub what: String,
    pub detail: String,
    /// Measured value and the limit, both with their unit.
    pub measure: Option<(String, String)>,
    /// Text that is added to the rule's reason (the numbers of this case).
    pub extra: String,
    pub faces: Vec<usize>,
    pub at: V,
}

pub fn hit(rules: &Rules, s: HitSpec) -> Hit {
    hit_with(rules, s, &[])
}

/// A finding whose check found the conditions in `met`: a fix with a `when` is offered only
/// when its condition is among them.
pub fn hit_with(rules: &Rules, s: HitSpec, met: &[&str]) -> Hit {
    let (rule, unknown) = (rules.rules.get(s.rule), t("rule.unknown"));
    let (title, why, document, page, sev, sugg) = match rule {
        Some(r) => (
            r.title.as_str(),
            r.why.as_str(),
            (!r.source.is_empty()).then(|| r.document()),
            r.page(),
            r.severity,
            r.suggestions
                .iter()
                .filter(|g| g.when.as_deref().is_none_or(|w| met.contains(&w)))
                .map(|g| Suggestion {
                    fix: g.fix.clone(),
                    trade_off: g.trade_off.clone(),
                    confidence: Confidence::Sure,
                })
                .collect::<Vec<_>>(),
        ),
        None => (unknown, "", None, None, Severity::Note, Vec::new()),
    };
    let (measured, limit) = match s.measure {
        Some((m, l)) => (Some(m), Some(l)),
        None => (None, None),
    };
    let text = if s.extra.is_empty() {
        why.to_string()
    } else {
        format!("{why} {}", s.extra)
    };
    let finding = Finding {
        tool: "machinability".into(),
        rule_id: s.rule.into(),
        severity: s.severity.unwrap_or(sev),
        what: format!("{title}: {}", s.what),
        location: Location {
            detail: Some(s.detail),
            ..Location::default()
        },
        why: Why {
            text,
            measured,
            limit,
            source: Source {
                document,
                page,
                ncfact: None,
            },
        },
        no_safe_suggestion: sugg.is_empty().then(|| t("rule.no_fix").to_string()),
        suggestions: sugg,
    };
    Hit {
        finding,
        faces: s.faces,
        at: s.at,
        points: None,
    }
}

pub fn p3(v: V) -> String {
    // A coordinate that rounds to zero prints as 0.0, never -0.0: the sign of a tiny rounding
    // error must not change the text (an inside-out file gives the same findings).
    let c = |x: f64| match format!("{x:.1}") {
        t if t == "-0.0" => "0.0".to_string(),
        t => t,
    };
    format!("({}, {}, {})", c(v[0]), c(v[1]), c(v[2]))
}

#[cfg(test)]
mod p3_tests {
    #[test]
    fn a_coordinate_near_zero_has_no_sign() {
        assert_eq!(super::p3([-0.0, -0.04, 0.04]), "(0.0, 0.0, 0.0)");
        assert_eq!(super::p3([-1.25, 2.0, -0.06]), "(-1.2, 2.0, -0.1)");
    }
}
