//! Comparison of two commits of a read-only checkout. Our own design
//! (CamCraftLabs#116); git is called as an external program.

use std::{collections::BTreeMap, path::Path, process::Command};

use serde::Serialize;

use crate::{
    extract::{SkippedItem, TypeShape, extract_items},
    findings,
    manifest::Manifest,
};

/// One saved type whose shape, presence or absence changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Removed,
    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeChange {
    pub file: String,
    pub name: String,
    pub kind: ChangeKind,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
}

/// The result of comparing two commits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Comparison {
    pub schema_version: u32,
    pub old_ref: String,
    pub new_ref: String,
    pub old_commit: String,
    pub new_commit: String,
    pub old_type_count: usize,
    pub new_type_count: usize,
    pub aggregate_old_hash: String,
    pub aggregate_new_hash: String,
    pub shape_changed: bool,
    pub changed_types: Vec<TypeChange>,
    pub versions_old: BTreeMap<String, u32>,
    pub versions_new: BTreeMap<String, u32>,
    pub version_changed: bool,
    pub fixture_present: bool,
    pub fixture_files: Vec<String>,
    pub skipped: Vec<SkippedItem>,
    pub findings: Vec<findings::Finding>,
}

impl Comparison {
    /// True when at least one finding is reported.
    pub fn has_findings(&self) -> bool {
        !self.findings.is_empty()
    }
}

/// A read-only git helper for one checkout.
pub struct Git<'a> {
    checkout: &'a Path,
}

impl<'a> Git<'a> {
    /// Opens a checkout path.
    pub fn new(checkout: &'a Path) -> Self {
        Self { checkout }
    }

    /// Resolves a ref to a commit id.
    pub fn rev_parse(&self, revision: &str) -> Result<String, String> {
        let commit = self
            .git(&["rev-parse", "--verify", &format!("{revision}^{{commit}}")])?
            .trim()
            .to_string();
        if commit.is_empty() {
            Err(format!("git rev-parse {revision}: empty result"))
        } else {
            Ok(commit)
        }
    }

    /// Reads one file at a ref.
    pub fn show(&self, revision: &str, path: &str) -> Result<String, String> {
        self.git(&["show", &format!("{revision}:{path}")])
    }

    /// Lists files under a path at a ref.
    pub fn ls_files(&self, revision: &str, path: &str) -> Result<Vec<String>, String> {
        let text = self.git(&["ls-tree", "-r", "--name-only", revision, "--", path])?;
        Ok(text
            .lines()
            .map(str::to_string)
            .filter(|line| !line.is_empty())
            .collect())
    }

    /// Lists changed files between two refs.
    pub fn diff_names(&self, old: &str, new: &str) -> Result<Vec<String>, String> {
        let text = self.git(&["diff", "--name-only", old, new])?;
        Ok(text
            .lines()
            .map(str::to_string)
            .filter(|line| !line.is_empty())
            .collect())
    }

    /// The common ancestor of two refs: the base of a merged pull request.
    pub fn merge_base(&self, old: &str, new: &str) -> Result<String, String> {
        Ok(self.git(&["merge-base", old, new])?.trim().to_string())
    }

    /// Lists first-parent merge commits that touch a path, newest first.
    pub fn merge_log(
        &self,
        revision: &str,
        count: usize,
        path: &str,
    ) -> Result<Vec<Merge>, String> {
        let count = count.to_string();
        let text = self.git(&[
            "log",
            "--first-parent",
            "--merges",
            &format!("-n{count}"),
            "--format=%H%x1f%P%x1f%s",
            revision,
            "--",
            path,
        ])?;
        text.lines()
            .filter(|line| !line.is_empty())
            .map(Merge::parse)
            .collect()
    }

    fn git(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.checkout)
            .args(args)
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git {} failed: {}", args.join(" "), stderr.trim()));
        }
        String::from_utf8(output.stdout).map_err(|e| format!("git {}: {e}", args.join(" ")))
    }
}

/// One merge commit from the replay history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merge {
    pub commit: String,
    pub base: String,
    pub head: String,
    pub subject: String,
}

impl Merge {
    fn parse(line: &str) -> Result<Self, String> {
        let mut fields = line.split('\x1f');
        let commit = fields
            .next()
            .ok_or_else(|| format!("git log line has no commit: {line}"))?;
        let parents: Vec<&str> = fields
            .next()
            .unwrap_or_default()
            .split(' ')
            .filter(|parent| !parent.is_empty())
            .collect();
        if parents.len() != 2 {
            return Err(format!(
                "merge commit has {} parents: {line}",
                parents.len()
            ));
        }
        Ok(Self {
            commit: commit.to_string(),
            base: parents[0].to_string(),
            head: parents[1].to_string(),
            subject: fields.next().unwrap_or_default().to_string(),
        })
    }

    /// The CamCraft pull request number, when the subject names one.
    pub fn pull_request(&self) -> Option<u32> {
        let mut parts = self.subject.split_whitespace();
        if parts.next()? != "Merge" || parts.next()? != "pull" || parts.next()? != "request" {
            return None;
        }
        parts.next()?.trim_start_matches('#').parse().ok()
    }
}

/// Fingerprints every saved type under the manifest roots at one ref.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fingerprints {
    pub types: BTreeMap<String, TypeShape>,
    pub skipped: Vec<SkippedItem>,
}

/// True for a `.rs` file that can carry a saved type: not a test module
/// file (`*_tests.rs`, `tests.rs`) and not under a `tests/` directory.
pub fn is_saved_source_path(path: &str) -> bool {
    if !path.ends_with(".rs") {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    !(name.ends_with("_tests.rs") || name == "tests.rs" || path.contains("/tests/"))
}

/// Fingerprints every saved type under the manifest roots at one ref,
/// and records the items the extractor could not read.
pub fn fingerprints(
    git: &Git<'_>,
    manifest: &Manifest,
    revision: &str,
) -> Result<Fingerprints, String> {
    let mut out = Fingerprints::default();
    for root in &manifest.source_roots {
        for path in git.ls_files(revision, root)? {
            if !is_saved_source_path(&path) {
                continue;
            }
            let text = git.show(revision, &path)?;
            let file = extract_items(&path, &text);
            for shape in file.shapes {
                out.types
                    .insert(format!("{}::{}", shape.file, shape.name), shape);
            }
            out.skipped.extend(file.skipped);
        }
    }
    Ok(out)
}

/// Compares two commits and builds the shared findings.
pub fn compare(
    git: &Git<'_>,
    manifest: &Manifest,
    old_ref: &str,
    new_ref: &str,
) -> Result<Comparison, String> {
    let old_commit = git.rev_parse(old_ref)?;
    let new_commit = git.rev_parse(new_ref)?;
    let old_fingerprints = fingerprints(git, manifest, &old_commit)?;
    let new_fingerprints = fingerprints(git, manifest, &new_commit)?;
    let old_types = &old_fingerprints.types;
    let new_types = &new_fingerprints.types;
    let changed_types = changed(old_types, new_types);
    let shape_changed = !changed_types.is_empty();
    let versions_old = versions(git, manifest, &old_commit)?;
    let versions_new = versions(git, manifest, &new_commit)?;
    let version_changed = versions_old != versions_new;
    let fixture_files = fixture_files(git, manifest, &old_commit, &new_commit)?;
    let fixture_present = !fixture_files.is_empty();
    let findings = findings::for_comparison(
        &changed_types,
        shape_changed,
        version_changed,
        &versions_new,
        fixture_present,
        &manifest.fixture_paths,
    );
    let mut skipped = old_fingerprints.skipped;
    for item in new_fingerprints.skipped {
        if !skipped.contains(&item) {
            skipped.push(item);
        }
    }
    Ok(Comparison {
        schema_version: crate::manifest::SCHEMA_VERSION,
        old_ref: old_ref.to_string(),
        new_ref: new_ref.to_string(),
        old_commit,
        new_commit,
        old_type_count: old_types.len(),
        new_type_count: new_types.len(),
        aggregate_old_hash: aggregate_hash(old_types),
        aggregate_new_hash: aggregate_hash(new_types),
        shape_changed,
        changed_types,
        versions_old,
        versions_new,
        version_changed,
        fixture_present,
        fixture_files,
        skipped,
        findings,
    })
}

fn changed(
    old: &BTreeMap<String, TypeShape>,
    new: &BTreeMap<String, TypeShape>,
) -> Vec<TypeChange> {
    let mut out = Vec::new();
    for (key, new_shape) in new {
        match old.get(key) {
            None => out.push(TypeChange {
                file: new_shape.file.clone(),
                name: new_shape.name.clone(),
                kind: ChangeKind::Added,
                old_hash: None,
                new_hash: Some(new_shape.hash.clone()),
            }),
            Some(old_shape) if old_shape.hash != new_shape.hash => out.push(TypeChange {
                file: new_shape.file.clone(),
                name: new_shape.name.clone(),
                kind: ChangeKind::Changed,
                old_hash: Some(old_shape.hash.clone()),
                new_hash: Some(new_shape.hash.clone()),
            }),
            Some(_) => {}
        }
    }
    for (key, old_shape) in old {
        if !new.contains_key(key) {
            out.push(TypeChange {
                file: old_shape.file.clone(),
                name: old_shape.name.clone(),
                kind: ChangeKind::Removed,
                old_hash: Some(old_shape.hash.clone()),
                new_hash: None,
            });
        }
    }
    out
}

/// Reads every project version constant from the version file.
pub fn versions(
    git: &Git<'_>,
    manifest: &Manifest,
    revision: &str,
) -> Result<BTreeMap<String, u32>, String> {
    let text = git.show(revision, &manifest.version_file)?;
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("pub const ") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if (name != "PROJECT_VERSION" && !name.ends_with("_PROJECT_VERSION"))
            || !tail.trim().starts_with("u32")
        {
            continue;
        }
        let Some(value) = tail.split('=').nth(1) else {
            continue;
        };
        let value = value.split(';').next().unwrap_or_default().trim();
        if let Ok(value) = value.parse::<u32>() {
            out.insert(name.to_string(), value);
        }
    }
    if out.is_empty() {
        return Err(format!(
            "{}: no `pub const *VERSION: u32 = N;` found",
            manifest.version_file
        ));
    }
    Ok(out)
}

fn fixture_files(
    git: &Git<'_>,
    manifest: &Manifest,
    old: &str,
    new: &str,
) -> Result<Vec<String>, String> {
    let prefixes: Vec<String> = manifest
        .fixture_paths
        .iter()
        .map(|path| format!("{}/", path.trim_end_matches('/')))
        .collect();
    Ok(git
        .diff_names(old, new)?
        .into_iter()
        .filter(|path| {
            prefixes
                .iter()
                .any(|prefix| path.starts_with(prefix.as_str()))
        })
        .filter(|path| {
            let lower = path.to_lowercase();
            manifest
                .fixture_markers
                .iter()
                .any(|marker| lower.contains(&marker.to_lowercase()))
        })
        .collect())
}

/// One hash over the sorted member hashes, so one value names the whole set.
pub fn aggregate_hash(types: &BTreeMap<String, TypeShape>) -> String {
    let mut text = String::new();
    for (key, shape) in types {
        text.push_str(key);
        text.push('\0');
        text.push_str(&shape.hash);
        text.push('\n');
    }
    crate::extract::shape_hash(&text)
}
