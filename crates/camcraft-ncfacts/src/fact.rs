//! ncfacts v1 record: one claim about a control, with its source. Our own format (CamCraftLabs#2).
//! A v0 line (`"verified":"yes"`) still reads: it means `trust: "page-checked"`.

use serde::{Deserialize, Serialize};

/// Trust level of a claim (CamCraftLabs#2 scope 1, finished in #91).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trust {
    /// A checker pass compared the claim with the cited page and agreed. The v0
    /// value `"verified":"yes"` maps here.
    #[serde(rename = "page-checked")]
    PageChecked,
    /// A second, independent extraction of the same page reached the same claim.
    #[serde(rename = "independent-extraction-agrees")]
    IndependentExtractionAgrees,
    /// A test program or a real cut on a named control and version confirmed the claim.
    #[serde(rename = "machine-confirmed")]
    MachineConfirmed,
}

impl Trust {
    /// True at every trust level: the claim was checked, at this level. v0 had the
    /// single `verified: yes`; v1 names the level. A level added later that is not
    /// a check stays unverified until it is named here (CamCraftLabs#2).
    pub const fn is_verified(self) -> bool {
        matches!(
            self,
            Self::PageChecked | Self::IndependentExtractionAgrees | Self::MachineConfirmed
        )
    }
}

/// Reads the trust level from either field name and value: v1 `trust` with the three
/// levels, or the v0 `verified` field with its single value `yes`.
fn trust_of<'de, D>(d: D) -> Result<Trust, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = <String as serde::Deserialize>::deserialize(d)?;
    match s.as_str() {
        "page-checked" | "yes" => Ok(Trust::PageChecked),
        "independent-extraction-agrees" => Ok(Trust::IndependentExtractionAgrees),
        "machine-confirmed" => Ok(Trust::MachineConfirmed),
        other => Err(serde::de::Error::unknown_variant(
            other,
            &[
                "page-checked",
                "independent-extraction-agrees",
                "machine-confirmed",
            ],
        )),
    }
}

/// One line of a `data/ncfacts/<control>.jsonl` file.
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
    /// Link to the document, only when the publisher offers it freely (for example
    /// the LinuxCNC or GRBL documentation). Absent for documents that are not free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 1-based page (PDF page index, or section index for web sources) of the citation.
    pub pdf_page: u32,
    /// The page number printed on the cited page, when it differs from `pdf_page`.
    /// A person with a paper manual looks for this number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printed_page: Option<u32>,
    /// SHA-256 (64 lower-case hex characters) of the source document, so that two
    /// people can confirm they cite the same edition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    /// Who or what extracted the claim (a person, a model name, a tool).
    pub extractor: String,
    /// Trust level. v0 files say `"verified":"yes"`, which reads as `PageChecked`;
    /// the writer always emits `trust`.
    #[serde(alias = "verified", deserialize_with = "trust_of")]
    pub trust: Trust,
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

    /// The page a person looks for: the printed page when known, else the PDF page.
    pub fn citation_page(&self) -> u32 {
        self.printed_page.unwrap_or(self.pdf_page)
    }

    /// The citation as `<source> <edition> p.<printed_page or pdf_page>`, the form
    /// nc-lint findings print (CamCraftLabs#2, owner scope 2026-12-06).
    pub fn citation(&self) -> String {
        match &self.edition {
            Some(e) => format!("{} {e} p.{}", self.source, self.citation_page()),
            None => format!("{} p.{}", self.source, self.citation_page()),
        }
    }

    /// Sort order of a data file: key, then object, source and page. Must be strictly increasing.
    pub fn sort_key(&self) -> (Key<'_>, &str, &str, u32) {
        (self.key(), &self.object, &self.source, self.pdf_page)
    }
}
