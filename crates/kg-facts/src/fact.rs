//! kg-facts v0 record: one claim about a control, with its source. Our own format (CamCraftLabs#2).

use serde::{Deserialize, Serialize};

/// Trust level of a claim. v0 exports only claims a second pass checked against the cited page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verified {
    /// A checker pass compared the claim with the cited page and agreed.
    #[serde(rename = "yes")]
    Yes,
}

/// One line of a `data/kg-facts/<control>.jsonl` file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    /// Control id, the same as the file stem, e.g. `haas-ngc-mill`.
    pub control: String,
    /// The item the claim is about: a code, word, parameter, alarm, ...
    pub subject: String,
    /// Narrows the subject (a mode, a machine type, a source context). Empty when none,
    /// but always present: the schema requires it, so the loader has no default for it.
    pub qualifier: String,
    /// Relation name in snake_case, e.g. `in_modal_group`, `cancels`.
    pub predicate: String,
    /// The value of the claim.
    pub object: String,
    /// A short explanation in our own words. Absent when the audit dropped it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Public identifier of the source document (title and/or part number).
    pub source: String,
    /// Edition, revision or date of the source, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    /// 1-based page (PDF page index, or section index for web sources) of the citation.
    pub pdf_page: u32,
    /// Who or what extracted the claim (a person, a model name, a tool).
    pub extractor: String,
    /// Trust level.
    pub verified: Verified,
    /// Date of the extraction, `YYYY-MM-DD`.
    pub extracted_at: String,
}

/// The stable key of a fact. Several claims may share one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key<'a> {
    pub control: &'a str,
    pub subject: &'a str,
    pub qualifier: &'a str,
    pub predicate: &'a str,
}

impl Fact {
    /// The fact's key: control, subject, qualifier, predicate.
    pub fn key(&self) -> Key<'_> {
        Key {
            control: &self.control,
            subject: &self.subject,
            qualifier: &self.qualifier,
            predicate: &self.predicate,
        }
    }

    /// Sort order of a data file: key, then object, source and page. Must be strictly increasing.
    pub fn sort_key(&self) -> (Key<'_>, &str, &str, u32) {
        (self.key(), &self.object, &self.source, self.pdf_page)
    }
}
