//! ncfacts v0 loader: reads `<control>.jsonl` files, checks the key rules, answers queries.
//! Implements our own open format for CamCraftLabs#2 (docs/ncfacts.md); no third-party source.
//!
//! The small stable API: [`FactSet::load`] and [`FactSet::query`].

mod error;
mod fact;
mod query;
mod validate;

use std::path::Path;

pub use error::Error;
pub use fact::{Fact, Key, Verified};
pub use query::Query;
pub use validate::{check_fact, check_order};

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
        return Err(Error::invalid(
            None,
            Some(n),
            "no newline at end of file".into(),
        ));
    };
    for (i, line) in body.split('\n').enumerate() {
        let n = i + 1;
        if line.contains('\r') {
            return Err(Error::invalid(
                None,
                Some(n),
                "carriage return (use \\n line ends)".into(),
            ));
        }
        if line.trim().is_empty() {
            return Err(Error::invalid(None, Some(n), "empty line".into()));
        }
        let f: Fact =
            serde_json::from_str(line).map_err(|e| Error::invalid(None, Some(n), e.to_string()))?;
        check_fact(&f, control).map_err(|m| Error::invalid(None, Some(n), m))?;
        facts.push(f);
    }
    check_order(&facts).map_err(|m| Error::invalid(None, None, m))?;
    Ok(facts)
}

/// Loads one `<control>.jsonl` file.
pub fn load_file(path: &Path) -> Result<Vec<Fact>, Error> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::invalid(Some(path), None, "file name is not valid UTF-8".into()))?;
    let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_jsonl(&text, Some(stem)).map_err(|e| e.in_file(path))
}

/// All facts of a data directory, in file order (controls sorted by name).
#[derive(Debug, Default, Clone)]
pub struct FactSet {
    facts: Vec<Fact>,
}

impl FactSet {
    /// Loads every `*.jsonl` file of the directory `dir`.
    pub fn load(dir: &Path) -> Result<Self, Error> {
        let io = |source| Error::Io {
            path: dir.to_path_buf(),
            source,
        };
        let mut files = Vec::new();
        for entry in std::fs::read_dir(dir).map_err(io)? {
            let p = entry.map_err(io)?.path();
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
            check_fact(f, None).map_err(|m| Error::invalid(None, Some(i + 1), m))?;
        }
        facts.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        check_order(&facts).map_err(|m| Error::invalid(None, None, m))?;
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

    /// The facts that match every field the query sets, in file order.
    pub fn query<'a>(&'a self, q: &'a Query) -> impl Iterator<Item = &'a Fact> {
        self.facts.iter().filter(move |f| q.matches(f))
    }

    /// All claims under one key.
    pub fn by_key<'a>(&'a self, key: Key<'a>) -> impl Iterator<Item = &'a Fact> {
        self.facts.iter().filter(move |f| f.key() == key)
    }
}
