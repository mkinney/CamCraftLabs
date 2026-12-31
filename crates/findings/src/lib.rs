//! Shared finding form (CamCraftLabs#34): what, why it matters, severity,
//! suggestions and a stable rule id. Original design; no outside source.

pub mod bidi;
pub mod catalog;
pub mod data_text;
pub mod letters;
mod markdown;
pub mod packed;
pub mod plural;
mod shop;
mod text;

pub use markdown::render_markdown;
pub use shop::{Fix, MAX_FACES, Section, ShopItem, ShopReport, part_name};
pub use text::render_text;

use serde::{Deserialize, Serialize};

/// Schema version of the JSON form. Raise it when a field changes meaning.
pub const SCHEMA_VERSION: u32 = 1;

/// One shared scale for all tools, most serious first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Can hurt a person or the machine (crash, gouge into the fixture, wrong tool).
    Unsafe,
    /// The program or part will fail: an alarm, a stop, a scrapped part.
    WillFail,
    /// Works, but costs time, tool life or surface quality.
    Costly,
    /// Worth knowing; no action is needed.
    Note,
}

impl Severity {
    /// The word that renderers print.
    pub fn label(self) -> &'static str {
        match self {
            Severity::Unsafe => "unsafe",
            Severity::WillFail => "will fail",
            Severity::Costly => "costly",
            Severity::Note => "note",
        }
    }
}

/// How sure the tool is that a fix is right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    #[default]
    Sure,
    /// The tool does not know enough about the job; the user must decide.
    Unsure,
}

/// Where the problem is. Every part is optional, because tools differ:
/// nc-lint knows a file, line and block; a design check knows a face or edge.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub file: Option<String>,
    /// 1-based NC line.
    pub line: Option<usize>,
    /// The text of the NC block.
    pub block: Option<String>,
    /// Operation, face or edge, in the tool's own words (for example `face 12`).
    pub detail: Option<String>,
}

impl Location {
    /// True when no part is set.
    pub fn is_empty(&self) -> bool {
        self.file.is_none() && self.line.is_none() && self.block.is_none() && self.detail.is_none()
    }
}

/// Where the reason comes from: a document and page, or an ncfact id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub document: Option<String>,
    pub page: Option<u32>,
    /// The ncfact that the rule uses, as `control/subject/predicate`.
    pub ncfact: Option<String>,
}

impl Source {
    /// `doc p.N`, `ncfact id`, or both.
    pub fn show(&self) -> String {
        let mut parts = Vec::new();
        if let Some(d) = &self.document {
            parts.push(match self.page {
                Some(p) => format!("{d} p.{p}"),
                None => d.clone(),
            });
        }
        if let Some(n) = &self.ncfact {
            parts.push(format!("ncfact {n}"));
        }
        parts.join("; ")
    }
}

/// The reason, in plain machining terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Why {
    pub text: String,
    /// The measured value, with its unit, when the check measures one.
    pub measured: Option<String>,
    /// The limit that it is compared with.
    pub limit: Option<String>,
    pub source: Source,
}

/// One possible fix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    pub fix: String,
    pub trade_off: String,
    #[serde(default)]
    pub confidence: Confidence,
}

/// One finding in the common form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// The tool that found it (`nc-lint`, `cl-check`, ...).
    pub tool: String,
    /// Stable id, so that a user can look the rule up or turn it off for a job.
    pub rule_id: String,
    pub severity: Severity,
    /// The problem, in one sentence.
    pub what: String,
    pub location: Location,
    pub why: Why,
    /// Possible fixes, best first. Empty only when `no_safe_suggestion` is set.
    pub suggestions: Vec<Suggestion>,
    /// Why no safe fix can be offered (the finding then has no suggestions).
    pub no_safe_suggestion: Option<String>,
}

impl Finding {
    /// Checks that every field of the form is filled. A tool calls this in
    /// its tests for the seeded case of each rule.
    pub fn validate(&self) -> Result<(), String> {
        let id = &self.rule_id;
        let need = |ok: bool, what: &str| ok.then_some(()).ok_or(format!("{id}: {what}"));
        need(!self.tool.trim().is_empty(), "tool is empty")?;
        need(!id.trim().is_empty(), "rule id is empty")?;
        need(!self.what.trim().is_empty(), "what is empty")?;
        need(!self.location.is_empty(), "no location")?;
        need(!self.why.text.trim().is_empty(), "why is empty")?;
        need(!self.why.source.show().is_empty(), "why has no source")?;
        need(
            self.why.measured.is_some() == self.why.limit.is_some(),
            "measured and limit go together",
        )?;
        for s in &self.suggestions {
            need(
                !s.fix.trim().is_empty() && !s.trade_off.trim().is_empty(),
                "a suggestion needs a fix and a trade-off",
            )?;
        }
        match (&self.no_safe_suggestion, self.suggestions.is_empty()) {
            (None, true) => Err(format!("{id}: no suggestion and no reason for none")),
            (Some(_), false) => Err(format!("{id}: suggestions and no_safe_suggestion both set")),
            (Some(r), true) => need(!r.trim().is_empty(), "no_safe_suggestion is empty"),
            (None, false) => Ok(()),
        }
    }
}

/// A list of findings with the schema version: the file that the web pages read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u32,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn new(findings: Vec<Finding>) -> Self {
        Report {
            schema_version: SCHEMA_VERSION,
            findings,
        }
    }

    /// The JSON text of the report.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("findings json: {e}"))
    }

    /// Reads a report; rejects another schema version.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let r: Report = serde_json::from_str(text).map_err(|e| format!("findings json: {e}"))?;
        if r.schema_version != SCHEMA_VERSION {
            return Err(format!(
                "findings json: schema version {} (this reader knows {SCHEMA_VERSION})",
                r.schema_version
            ));
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests;
