//! The mold rule table (data/mold/rules.json, and one file per rule, source and open question in
//! rules/, sources/ and open_questions/, CamCraftLabs#695), in machinability's form, with the
//! source registry that the other data files point to, and the open source questions.
//! Provenance: our own rule texts and checks; the sources are named in the data.

use crate::collected;
use findings::Severity;
use machinability::rules::fill;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSuggestion {
    pub fix: String,
    pub trade_off: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub severity: Severity,
    pub title: String,
    pub why: String,
    /// The numbers of the rule, in our own words.
    pub numbers: String,
    /// The process ids (data/mold/processes.json) where the rule applies.
    pub processes: Vec<String>,
    /// One source or more, separated by `"; "`.
    pub source: String,
    pub source_checked: bool,
    /// The page of each source in `source`, in the same order: the printed page of a book, or
    /// `PDF p. N` for a copy without printed page numbers, `section ...` for a copy with no fixed
    /// pages, or for a web page its section and the date it was read.
    #[serde(default)]
    pub pages: Vec<String>,
    /// Open questions (ids of `open_questions`) that leave a part of this rule without a source.
    #[serde(default)]
    pub open: Vec<String>,
    pub suggestions: Vec<RuleSuggestion>,
    /// The numbers that the part check (CamCraftLabs#232) reads, by key. Only the rules that
    /// the part check runs have them.
    #[serde(default)]
    pub limits: BTreeMap<String, f64>,
    /// True for a rule of the plastic part check that its lists show (the "what was checked" list,
    /// the MCP tool). Such a rule has a sketch and a seeded case.
    #[serde(default)]
    pub part_check: bool,
    /// The file in crates/mold/tests that seeds the rule, when no part of expected.json fires it.
    #[serde(default)]
    pub seeded_by: Option<String>,
}

/// A source that the value tables point to by id.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEntry {
    pub cite: String,
    /// `book`, `datasheet`, `manual` (library copies) or `web`.
    pub kind: String,
}

/// An open source question of section 10 of the research file (or found by the text check):
/// always not checked, until a source answers it or the owner decides it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenQuestion {
    pub question: String,
    /// The item of section 10 of docs/decisions/226-mold-research.md, or 0 when the text check
    /// of CamCraftLabs#231 found it.
    pub section10: u32,
    /// What would close it: `source` (a page to find), `owner` (a decision) or `test` (a trial).
    pub needs: String,
    pub source_checked: bool,
}

/// A tip of a manufacturing service (section 2.4 of the research file), in our own words, with
/// the rules that it informs. Services are web pages, so the page is the section and the date
/// it was read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceTip {
    pub tip: String,
    pub numbers: String,
    pub source: String,
    pub page: String,
    pub rules: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub version: u32,
    pub note: String,
    #[serde(default)]
    pub sources: BTreeMap<String, SourceEntry>,
    #[serde(default)]
    pub rules: BTreeMap<String, Rule>,
    pub service_tips: BTreeMap<String, ServiceTip>,
    #[serde(default)]
    pub open_questions: BTreeMap<String, OpenQuestion>,
}

/// The length of a cite that a rule's source must share with its registry entry: enough to
/// tell the books apart, short enough to allow a topic after the title.
const CITE_PREFIX: usize = 24;

/// True when a rule's (non-web) source names a book, data sheet or manual of the registry.
pub fn in_registry(rules: &Rules, source: &str) -> bool {
    rules.sources.values().any(|s| {
        let n = s.cite.len().min(CITE_PREFIX);
        s.cite.is_char_boundary(n) && source.starts_with(&s.cite[..n])
    })
}

const OWN_RULE: &str = "Own rule";
pub const SOURCE_KINDS: [&str; 4] = ["book", "datasheet", "manual", "web"];

/// A web source names its URL; its `pages` entry is the section and the date it was read.
pub fn is_web(source: &str) -> bool {
    source.contains("https://") || source.contains("http://")
}

/// A page that a handbook numbers by chapter, `6-5` (chapter 6, page 5), not a range: the part
/// after the dash is a smaller number than the part before it, which no range of pages is.
fn chapter_page(page: &str) -> bool {
    match page.split_once('-') {
        Some((a, b)) => matches!(
            (a.trim().parse::<u32>(), b.trim().parse::<u32>()),
            (Ok(a), Ok(b)) if b < a
        ),
        None => false,
    }
}

impl Rule {
    pub fn sources(&self) -> Vec<&str> {
        self.source.split("; ").map(str::trim).collect()
    }

    pub fn is_own(&self) -> bool {
        self.source.starts_with(OWN_RULE)
    }

    /// True when the rule cites a book, data sheet or manual (a source with printed pages).
    pub fn cites_a_book(&self) -> bool {
        !self.is_own() && self.sources().iter().any(|s| !is_web(s))
    }

    /// The source as a finding shows it: each source with its page once checked.
    pub fn document(&self) -> String {
        if !self.source_checked {
            return format!("{} (page not yet checked)", self.source);
        }
        if self.is_own() || self.pages.len() != self.sources().len() {
            return self.source.clone();
        }
        self.sources()
            .iter()
            .zip(&self.pages)
            .map(|(src, page)| {
                let page = page.trim();
                // A copy with no fixed pages (a Word file) is cited by its section.
                if is_web(src) || page.starts_with("PDF") || page.starts_with("section ") {
                    format!("{src}, {page}")
                } else if page.contains(',') || (page.contains('-') && !chapter_page(page)) {
                    format!("{src}, pp. {page}")
                } else {
                    format!("{src}, p. {page}")
                }
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// The printed page as a number, when the rule cites one checked source with one page
    /// (as `machinability::rules::Rule::page`); otherwise the pages are in `document()`.
    pub fn page(&self) -> Option<u32> {
        match (self.source_checked, self.pages.as_slice()) {
            (true, [one]) if self.sources().len() == 1 => one.trim().parse().ok(),
            _ => None,
        }
    }
}

impl Rules {
    /// The rules of the plastic part check (CamCraftLabs#232), by id.
    pub fn part_check(&self) -> impl Iterator<Item = (&str, &Rule)> {
        self.rules
            .iter()
            .filter(|(_, r)| r.part_check)
            .map(|(id, r)| (id.as_str(), r))
    }

    /// A number of a rule's `limits`; an error names the rule and the key.
    pub fn limit(&self, rule: &str, key: &str) -> Result<f64, String> {
        self.rules
            .get(rule)
            .and_then(|r| r.limits.get(key))
            .copied()
            .ok_or(format!("mold rules.json: {rule} has no limit '{key}'"))
    }
}

pub fn parse_rules(json: &str) -> Result<Rules, String> {
    serde_json::from_str(json).map_err(|e| format!("mold rules.json: {e}"))
}

pub fn rules() -> Result<Rules, String> {
    let mut r = parse_rules(crate::RULES_JSON)?;
    fill("mold rules", &mut r.rules, collected::RULES)?;
    fill("mold sources", &mut r.sources, collected::SOURCES)?;
    fill(
        "mold open_questions",
        &mut r.open_questions,
        collected::OPEN_QUESTIONS,
    )?;
    Ok(r)
}

/// The rules that cite a book, a data sheet or a manual.
pub fn book_rules(rules: &Rules) -> Vec<&str> {
    rules
        .rules
        .iter()
        .filter(|(_, r)| r.cites_a_book())
        .map(|(id, _)| id.as_str())
        .collect()
}

/// The rules that cite a book whose pages nobody has opened yet. Each stays `source_checked:
/// false`, so that its findings say "page not yet checked", and names the open question that
/// asks for the pages. MOLD-RIB-TIP: CamCraftLabs#643.
pub const PAGES_NOT_READ: [(&str, &str); 1] = [("MOLD-RIB-TIP", "OPEN-RIB-TIP-PAGES")];

/// True when a rule names an open question that needs a source: it says that its pages are still
/// to be read, and its findings say "page not yet checked".
fn pages_open(rules: &Rules, r: &Rule) -> bool {
    r.open
        .iter()
        .filter_map(|q| rules.open_questions.get(q))
        .any(|q| q.needs == "source")
}

/// Problems with the sources of a rule table. A rule that cites a book must be checked and give
/// one page for each source, or name the open question that asks for its pages to be read; a page
/// list lines up with the sources; open questions exist and are not checked; source kinds are
/// known. A rule of `PAGES_NOT_READ` must also be unchecked and name its own question.
pub fn check_sources(rules: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    for (id, s) in &rules.sources {
        if !SOURCE_KINDS.contains(&s.kind.as_str()) {
            out.push(format!("source {id}: unknown kind {}", s.kind));
        }
        if (s.kind == "web") != is_web(&s.cite) {
            out.push(format!(
                "source {id}: kind {} does not match its cite",
                s.kind
            ));
        }
    }
    for (id, q) in &rules.open_questions {
        if q.source_checked {
            out.push(format!("{id}: an open question cannot be checked"));
        }
        if !["source", "owner", "test"].contains(&q.needs.as_str()) {
            out.push(format!("{id}: unknown need {}", q.needs));
        }
    }
    for (id, t) in &rules.service_tips {
        if !is_web(&t.source) {
            out.push(format!("{id}: a service tip cites a web page"));
        }
        if !t.page.contains("read 20") {
            out.push(format!(
                "{id}: a web page needs its section and the date it was read"
            ));
        }
        if t.rules.is_empty() {
            out.push(format!("{id}: a service tip names the rules it informs"));
        }
        for r in &t.rules {
            if !rules.rules.contains_key(r) {
                out.push(format!("{id}: unknown rule {r}"));
            }
        }
    }
    for (id, r) in &rules.rules {
        for s in r.sources() {
            if !is_web(s) && !r.is_own() && !in_registry(rules, s) {
                out.push(format!("{id}: source not in the registry: {s}"));
            }
        }
        for q in &r.open {
            if !rules.open_questions.contains_key(q) {
                out.push(format!("{id}: unknown open question {q}"));
            }
        }
        if r.limits.values().any(|v| !v.is_finite() || *v <= 0.0) {
            out.push(format!("{id}: a limit that is not a number above 0"));
        }
        if !r.limits.is_empty() && r.suggestions.is_empty() {
            out.push(format!("{id}: a rule of the part check has no suggestion"));
        }
        if r.source.trim().is_empty() {
            out.push(format!("{id}: no source"));
            continue;
        }
        if r.is_own() {
            if !r.pages.is_empty() {
                out.push(format!("{id}: own rule with pages"));
            }
            continue;
        }
        let n = r.sources().len();
        if r.pages.iter().any(|p| p.trim().is_empty()) {
            out.push(format!("{id}: empty page"));
        }
        for (src, page) in r.sources().iter().zip(&r.pages) {
            if is_web(src) != page.contains("read 20") {
                out.push(format!(
                    "{id}: page {page:?} does not fit its source (a web page gives its section and the date it was read, a book its page)"
                ));
            }
        }
        let unread = PAGES_NOT_READ.iter().find(|(rule, _)| rule == id);
        if let Some((_, q)) = unread
            && (r.source_checked || !r.open.iter().any(|o| o == q))
        {
            out.push(format!(
                "{id}: in PAGES_NOT_READ, so it must be unchecked and name {q}"
            ));
        }
        // An unchecked book rule is allowed only while it names an open question that says so.
        if r.cites_a_book() && !r.source_checked && !pages_open(rules, r) {
            out.push(format!(
                "{id}: cites a book but source_checked is false, and no open question asks for its pages"
            ));
        }
        if r.source_checked && r.pages.len() != n {
            out.push(format!(
                "{id}: source_checked is true but it gives {} page(s) for {n} source(s)",
                r.pages.len()
            ));
        } else if !r.pages.is_empty() && r.pages.len() != n {
            out.push(format!("{id}: {} page(s) for {n} source(s)", r.pages.len()));
        }
    }
    out
}
