// Reference record of data/refs/*.jsonl (docs/refs.md): one citation, metadata only, no document text.
use serde::{Deserialize, Serialize};

/// One citation. Field order is the order of the published files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ref {
    pub id: String,
    pub authors: Vec<String>,
    pub title: String,
    pub year: u32,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arxiv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isbn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    pub publisher: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub used_by: Vec<String>,
}

impl Ref {
    /// The merge key: DOI, else arXiv id, else ISBN (letters and digits only). The key is lower case.
    pub fn key(&self) -> Option<String> {
        if let Some(d) = &self.doi {
            return Some(format!("doi:{}", d.trim().to_lowercase()));
        }
        if let Some(a) = &self.arxiv {
            return Some(format!("arxiv:{}", a.trim().to_lowercase()));
        }
        self.isbn.as_ref().map(|i| {
            let s: String = i.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            format!("isbn:{}", s.to_lowercase())
        })
    }
}

/// Read a JSON Lines file of references. Errors name the line.
pub fn parse_jsonl(text: &str) -> Result<Vec<Ref>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let r: Ref = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", n + 1))?;
        out.push(r);
    }
    Ok(out)
}

/// Write references as JSON Lines, one record for each line.
pub fn to_jsonl(refs: &[Ref]) -> Result<String, String> {
    let mut s = String::new();
    for r in refs {
        s.push_str(&serde_json::to_string(r).map_err(|e| e.to_string())?);
        s.push('\n');
    }
    Ok(s)
}
