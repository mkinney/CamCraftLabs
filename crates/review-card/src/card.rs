//! The evidence card of one PR head (CamCraftLabs#31): which machine outputs
//! of CamCraft changed between `main` and the head, the risk class, the check
//! results and the reviews. Our own design; the inputs are CamCraft's own
//! posted programs and goldens (a directory tree of each).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::checks::CheckResult;
use crate::diff;
use crate::reviews::{Meta, Reviews};

pub const SCHEMA: u32 = 1;

/// Risk class, for information only: the maintainer decides what it means.
/// A: every output is byte-identical (a refusal text may differ).
/// B: a posted program or a golden changed, appeared or disappeared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Risk {
    A,
    B,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Identical,
    Changed,
    Added,
    Removed,
}

/// What an output file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A posted NC program (`.nc` and other post extensions).
    Program,
    /// A refusal text of a catalog case (`refusal.txt`).
    Refusal,
    /// A golden toolpath dump (`.cl`).
    Toolpath,
}

/// One output (a catalog case's program or a golden) on both sides.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Output {
    /// Path relative to the CamCraft checkout.
    pub path: String,
    /// `catalog` or `golden`.
    pub source: String,
    pub kind: Kind,
    pub status: Status,
    pub added: usize,
    pub removed: usize,
    /// The diff text, relative to the card directory (changed outputs only).
    pub diff_file: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Counts {
    pub total: usize,
    pub identical: usize,
    pub changed: usize,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pictures {
    /// `none`: no pictures. `text`: block-character plots, in pairs
    /// (`plots/<path>.before.txt`, `.after.txt`). `image` (CamCraftLabs#182):
    /// the text pairs, then PNG pairs of the same programs in the same order
    /// (`plots/<path>.before.png`, `.after.png`). A reader picks the plot
    /// pairs by the `plots/` prefix and file extension and falls back to the
    /// text pairs. Then, when the sides carry renders, CamCraft's own render
    /// of each changed operation, in pairs
    /// (`images/<case>__<n>-<operation>.before.png`, `.after.png`;
    /// CamCraftLabs#183).
    pub status: String,
    pub files: Vec<String>,
    /// Why an image side is blank or a case has no render. Absent in a card
    /// without notes, so cards of earlier builds read the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub schema: u32,
    pub pr: u64,
    pub head: String,
    pub base: String,
    pub risk: Risk,
    pub counts: Counts,
    pub outputs: Vec<Output>,
    pub checks: Vec<CheckResult>,
    pub meta: Option<Meta>,
    pub reviews: Option<Reviews>,
    pub pictures: Pictures,
}

/// The outputs of one checkout state: path to text.
pub type Tree = BTreeMap<String, String>;

const SOURCES: [(&str, &str); 2] = [
    ("examples/catalog", "catalog"),
    ("crates/app/tests/golden", "golden"),
];

/// Reads every output file under the known roots of a tree directory.
/// A missing root is an empty side (a tree may hold only a catalog).
pub fn read_tree(dir: &Path) -> Result<Tree, String> {
    let mut t = Tree::new();
    for (root, _) in SOURCES {
        let start = dir.join(root);
        if start.is_dir() {
            walk(&start, root, &mut t)?;
        }
    }
    Ok(t)
}

fn walk(dir: &Path, rel: &str, out: &mut Tree) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = format!("{rel}/{name}");
        let ft = e.file_type().map_err(|e| format!("{path}: {e}"))?;
        if ft.is_dir() {
            walk(&e.path(), &path, out)?;
        } else if ft.is_file() && kind_of(&name).is_some() {
            let bytes = std::fs::read(e.path()).map_err(|e| format!("{path}: {e}"))?;
            out.insert(path, decode(bytes));
        }
    }
    Ok(())
}

/// Text of a file without losing bytes: valid UTF-8 as it is; anything else
/// byte for byte as Latin-1 behind a marker, so two different binary files
/// never compare as identical.
fn decode(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => {
            let mut s = String::from("\u{0}not-utf8\n");
            s.extend(e.as_bytes().iter().map(|&b| char::from(b)));
            s
        }
    }
}

/// The kind of an output file name, or none for a file that is not an output.
pub fn kind_of(name: &str) -> Option<Kind> {
    if name == "refusal.txt" {
        return Some(Kind::Refusal);
    }
    let ext = name.rsplit_once('.')?.1;
    match ext {
        "cl" => Some(Kind::Toolpath),
        "nc" | "ISO" | "SBL" | "SBR" => Some(Kind::Program),
        _ => None,
    }
}

fn source_of(path: &str) -> &'static str {
    SOURCES
        .iter()
        .find(|(root, _)| path.starts_with(root))
        .map_or("catalog", |(_, s)| s)
}

/// Compares two trees. The diff texts are returned beside the outputs, in
/// the same order, so the caller decides where they are stored.
pub fn compare(base: &Tree, head: &Tree) -> Vec<(Output, Option<String>)> {
    let mut paths: Vec<&String> = base.keys().chain(head.keys()).collect();
    paths.sort();
    paths.dedup();
    paths
        .into_iter()
        .filter_map(|p| {
            let name = p.rsplit('/').next().unwrap_or(p);
            let kind = kind_of(name)?;
            let (old, new) = (base.get(p), head.get(p));
            let status = match (old, new) {
                (Some(a), Some(b)) if a == b => Status::Identical,
                (Some(_), Some(_)) => Status::Changed,
                (None, Some(_)) => Status::Added,
                (Some(_), None) => Status::Removed,
                (None, None) => return None,
            };
            Some(entry(p, kind, status, old, new))
        })
        .collect()
}

fn entry(
    path: &str,
    kind: Kind,
    status: Status,
    old: Option<&String>,
    new: Option<&String>,
) -> (Output, Option<String>) {
    let (added, removed, text) = if status == Status::Identical {
        (0, 0, None)
    } else {
        let ops = diff::diff(old.map_or("", |s| s), new.map_or("", |s| s));
        let (a, r) = diff::size(&ops);
        let mut text = diff::render(&ops, 3);
        if a == 0 && r == 0 {
            text = "The lines are the same; only line endings or the final newline differ.\n"
                .to_string();
        }
        (a, r, Some(text))
    };
    let out = Output {
        path: path.to_string(),
        source: source_of(path).to_string(),
        kind,
        status,
        added,
        removed,
        diff_file: None,
    };
    (out, text)
}

/// Risk class: B when any program or toolpath output is not identical.
/// A refusal text that differs alone stays class A.
pub fn risk(outputs: &[Output]) -> Risk {
    let moved = outputs
        .iter()
        .any(|o| o.kind != Kind::Refusal && o.status != Status::Identical);
    if moved { Risk::B } else { Risk::A }
}

pub fn counts(outputs: &[Output]) -> Counts {
    let n = |s: Status| outputs.iter().filter(|o| o.status == s).count();
    Counts {
        total: outputs.len(),
        identical: n(Status::Identical),
        changed: n(Status::Changed),
        added: n(Status::Added),
        removed: n(Status::Removed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(items: &[(&str, &str)]) -> Tree {
        items
            .iter()
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect()
    }

    const A: &str = "examples/catalog/2d/slots/slots.nc";
    const G: &str = "crates/app/tests/golden/arc_planes.cl";
    const R: &str = "examples/catalog/2d/drill-overfeed/refusal.txt";

    #[test]
    fn identical_trees_are_class_a() {
        let t = tree(&[(A, "G0 X1\n"), (G, "START 0 0 0\n")]);
        let outs: Vec<Output> = compare(&t, &t).into_iter().map(|x| x.0).collect();
        assert_eq!(outs.len(), 2);
        assert!(outs.iter().all(|o| o.status == Status::Identical));
        assert_eq!(risk(&outs), Risk::A);
        assert_eq!(counts(&outs).identical, 2);
    }

    #[test]
    fn changed_program_is_class_b_with_diff_size() {
        let base = tree(&[(A, "G0 X1\nG1 Y2\n")]);
        let head = tree(&[(A, "G0 X1\nG1 Y3\nG1 Y4\n")]);
        let r = compare(&base, &head);
        let (o, text) = &r[0];
        assert_eq!((o.status, o.added, o.removed), (Status::Changed, 2, 1));
        assert!(text.as_deref().is_some_and(|t| t.contains("-G1 Y2")));
        assert_eq!(risk(std::slice::from_ref(o)), Risk::B);
    }

    #[test]
    fn refusal_text_change_alone_stays_class_a() {
        let base = tree(&[(R, "post: blocked 400\n")]);
        let head = tree(&[(R, "post: blocked 500\n")]);
        let outs: Vec<Output> = compare(&base, &head).into_iter().map(|x| x.0).collect();
        assert_eq!(outs[0].status, Status::Changed);
        assert_eq!(risk(&outs), Risk::A);
    }

    #[test]
    fn added_and_removed_programs_are_class_b() {
        let base = tree(&[(A, "G0\n")]);
        let head = tree(&[(G, "START\n")]);
        let outs: Vec<Output> = compare(&base, &head).into_iter().map(|x| x.0).collect();
        let st: Vec<Status> = outs.iter().map(|o| o.status).collect();
        assert_eq!(st, vec![Status::Added, Status::Removed]);
        assert_eq!(outs[0].source, "golden");
        assert_eq!(risk(&outs), Risk::B);
    }

    #[test]
    fn files_that_are_not_outputs_are_ignored() {
        let t = tree(&[("examples/catalog/2d/slots/README.md", "x")]);
        assert!(compare(&t, &t).is_empty());
    }

    #[test]
    fn different_invalid_bytes_are_not_identical() {
        let a: Tree = [("x/a.nc".to_string(), decode(vec![0xff, b'\n']))].into();
        let b: Tree = [("x/a.nc".to_string(), decode(vec![0xfe, b'\n']))].into();
        let outs = compare(&a, &b);
        assert_eq!(outs[0].0.status, Status::Changed);
    }

    #[test]
    fn a_line_ending_only_change_says_so() {
        let a: Tree = [("x/a.nc".to_string(), "G0 X1\n".to_string())].into();
        let b: Tree = [("x/a.nc".to_string(), "G0 X1\r\n".to_string())].into();
        let outs = compare(&a, &b);
        assert_eq!(outs[0].0.status, Status::Changed);
        assert!(outs[0].1.as_deref().unwrap_or("").contains("line endings"));
    }
}
