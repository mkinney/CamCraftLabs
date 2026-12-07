//! ncfacts v0 loader: reads `data/ncfacts/<control>.jsonl`, checks the key rules, answers queries.
//! Implements our own open format for CamCraftLabs#2 (docs/ncfacts.md); no third-party source.

mod fact;
mod merge;
mod validate;

use std::fmt;
use std::path::{Path, PathBuf};

pub use fact::{Fact, Key, Verified};
pub use merge::{Coverage, Disagreement, MergeReport, merge};
pub use validate::{check_fact, check_order};

/// A load or validation error, with the file and line where it happened.
#[derive(Debug)]
pub struct Error {
    pub path: Option<PathBuf>,
    pub line: Option<usize>,
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(p) = &self.path {
            write!(f, "{}", p.display())?;
            if let Some(l) = self.line {
                write!(f, ":{l}")?;
            }
            write!(f, ": ")?;
        } else if let Some(l) = self.line {
            write!(f, "line {l}: ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

fn err(path: Option<&Path>, line: Option<usize>, message: String) -> Error {
    Error {
        path: path.map(Path::to_path_buf),
        line,
        message,
    }
}

/// Parses JSONL text (one fact per line) and checks every rule. `control` is the expected
/// control id (the file stem) when known. Lines end in `\n` only (no `\r`), and the last
/// line has its `\n`, as docs/ncfacts.md asks; writers produce exactly this form.
pub fn parse_jsonl(text: &str, control: Option<&str>) -> Result<Vec<Fact>, Error> {
    let mut facts = Vec::new();
    if text.is_empty() {
        return Ok(facts);
    }
    let Some(body) = text.strip_suffix('\n') else {
        let n = text.split('\n').count();
        return Err(err(None, Some(n), "no newline at end of file".into()));
    };
    for (i, line) in body.split('\n').enumerate() {
        let n = i + 1;
        if line.contains('\r') {
            return Err(err(
                None,
                Some(n),
                "carriage return (use \\n line ends)".into(),
            ));
        }
        if line.trim().is_empty() {
            return Err(err(None, Some(n), "empty line".into()));
        }
        let f: Fact = serde_json::from_str(line).map_err(|e| err(None, Some(n), e.to_string()))?;
        check_fact(&f, control).map_err(|m| err(None, Some(n), m))?;
        facts.push(f);
    }
    check_order(&facts).map_err(|m| err(None, None, m))?;
    Ok(facts)
}

/// Loads one `<control>.jsonl` file.
pub fn load_file(path: &Path) -> Result<Vec<Fact>, Error> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| err(Some(path), None, "file name is not valid UTF-8".into()))?;
    let text = std::fs::read_to_string(path)
        .map_err(|e| err(Some(path), None, format!("cannot read: {e}")))?;
    parse_jsonl(&text, Some(stem)).map_err(|mut e| {
        e.path = Some(path.to_path_buf());
        e
    })
}

/// All facts of a data directory, in file order (controls sorted by name).
#[derive(Debug, Default, Clone)]
pub struct FactSet {
    facts: Vec<Fact>,
}

impl FactSet {
    /// Loads every `*.jsonl` file of `dir`.
    pub fn load_dir(dir: &Path) -> Result<Self, Error> {
        let rd = std::fs::read_dir(dir)
            .map_err(|e| err(Some(dir), None, format!("cannot list: {e}")))?;
        let mut files = Vec::new();
        for entry in rd {
            let p = entry
                .map_err(|e| err(Some(dir), None, format!("cannot list: {e}")))?
                .path();
            if p.extension().is_some_and(|x| x == "jsonl") {
                files.push(p);
            }
        }
        files.sort();
        let mut facts = Vec::new();
        for f in &files {
            facts.extend(load_file(f)?);
        }
        Ok(Self { facts })
    }

    /// Builds a set from facts already in memory (checks each fact, sorts them).
    pub fn from_facts(mut facts: Vec<Fact>) -> Result<Self, Error> {
        for (i, f) in facts.iter().enumerate() {
            check_fact(f, None).map_err(|m| err(None, Some(i + 1), m))?;
        }
        facts.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        check_order(&facts).map_err(|m| err(None, None, m))?;
        Ok(Self { facts })
    }

    pub fn len(&self) -> usize {
        self.facts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Fact> {
        self.facts.iter()
    }

    /// The control ids present, sorted, without repeats.
    pub fn controls(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.facts.iter().map(|f| f.control.as_str()).collect();
        v.dedup();
        v
    }

    /// Facts of one control.
    pub fn by_control<'a>(&'a self, control: &'a str) -> impl Iterator<Item = &'a Fact> {
        self.facts.iter().filter(move |f| f.control == control)
    }

    /// Facts of one control about one subject (ASCII case-insensitive exact match).
    pub fn by_subject<'a>(
        &'a self,
        control: &'a str,
        subject: &'a str,
    ) -> impl Iterator<Item = &'a Fact> {
        self.by_control(control)
            .filter(move |f| f.subject.eq_ignore_ascii_case(subject))
    }

    /// All claims under one key.
    pub fn by_key<'a>(&'a self, key: Key<'a>) -> impl Iterator<Item = &'a Fact> {
        self.facts.iter().filter(move |f| f.key() == key)
    }
}
