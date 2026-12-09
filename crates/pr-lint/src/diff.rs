//! A reader of the unified diff format (the patch `git diff` and `gh pr diff`
//! print), for the pr-lint checks: per file, the paths, the status marks, the
//! added lines with their new-version numbers and a lower bound on the new
//! length. Original design; the format is the one git prints (RS-274-era patch
//! tools share it).

use crate::Status;

/// One line the patch adds, with its 1-based number in the new version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLine {
    pub line: usize,
    /// The line text without the leading `+`.
    pub text: String,
}

/// One file as the patch reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub added: Vec<AddedLine>,
    /// The greatest new-version line number any hunk declares.
    pub max_new_line: usize,
    /// True for `Binary files ... differ` or a `GIT binary patch` payload.
    pub binary: bool,
    pub new_file: bool,
    pub deleted: bool,
    pub renamed: bool,
}

impl ParsedFile {
    /// The status the marks of the patch carry.
    pub fn status(&self) -> Status {
        if self.deleted {
            Status::Deleted
        } else if self.renamed {
            Status::Renamed
        } else if self.new_file || self.old_path.is_none() {
            Status::Added
        } else {
            Status::Modified
        }
    }
}

/// Splits a patch into its files. A `diff --git` line starts a file; the paths
/// come from the `---`/`+++` lines (or the `rename from`/`rename to` lines of
/// a pure rename); a `GIT binary patch` payload is skipped whole.
pub fn parse(patch: &str) -> Vec<ParsedFile> {
    let mut files: Vec<ParsedFile> = Vec::new();
    let mut cur: Option<ParsedFile> = None;
    let mut new_line = 0usize;
    let mut in_hunk = false;
    let mut binary_payload = false;
    for line in patch.lines() {
        if binary_payload {
            if line.starts_with("diff --git ") {
                binary_payload = false;
            } else {
                continue;
            }
        }
        if line.starts_with("diff --git ") {
            if let Some(done) = cur.take() {
                push_file(&mut files, done);
            }
            cur = Some(ParsedFile::default());
            in_hunk = false;
            continue;
        }
        let Some(f) = cur.as_mut() else { continue };
        if line.starts_with("GIT binary patch") {
            f.binary = true;
            binary_payload = true;
            in_hunk = false;
        } else if let Some(rest) = line.strip_prefix("Binary files ") {
            f.binary = true;
            in_hunk = false;
            binary_paths(rest, f);
        } else if let Some(p) = line.strip_prefix("rename from ") {
            f.old_path = Some(p.to_string());
            f.renamed = true;
        } else if let Some(p) = line.strip_prefix("rename to ") {
            f.new_path = Some(p.to_string());
            f.renamed = true;
        } else if line.starts_with("new file mode ") {
            f.new_file = true;
        } else if line.starts_with("deleted file mode ") {
            f.deleted = true;
        } else if let Some(rest) = line.strip_prefix("--- ") {
            f.old_path = diff_path(rest);
        } else if let Some(rest) = line.strip_prefix("+++ ") {
            f.new_path = diff_path(rest);
        } else if let Some((new_start, count)) = hunk_bounds(line) {
            new_line = new_start;
            f.max_new_line = f.max_new_line.max(new_start + count.saturating_sub(1));
            in_hunk = true;
        } else if in_hunk && line.starts_with('+') {
            f.added.push(AddedLine {
                line: new_line,
                text: line[1..].to_string(),
            });
            new_line += 1;
        } else if in_hunk && (line.starts_with(' ') || line.is_empty()) {
            // A context line (an empty line inside a hunk is a context line
            // whose space some tools strip); a removed line moves only the
            // old side, so it is not handled here.
            new_line += 1;
        }
        // Any other line (index, mode, `\ No newline ...`) carries no lines.
    }
    if let Some(done) = cur.take() {
        push_file(&mut files, done);
    }
    files
}

/// Sets the paths of a `Binary files a/X and b/Y differ` line: it is the only
/// place a binary diff without a `GIT binary patch` payload names them.
fn binary_paths(rest: &str, f: &mut ParsedFile) {
    let Some(pair) = rest.strip_suffix(" differ") else {
        return;
    };
    let Some((old, new)) = pair.split_once(" and ") else {
        return;
    };
    f.old_path = diff_path(old);
    f.new_path = diff_path(new);
}

/// Keeps a parsed file only when it names a path or adds a line: a stray
/// `diff --git` with nothing under it is not a file of the PR.
fn push_file(files: &mut Vec<ParsedFile>, f: ParsedFile) {
    if f.old_path.is_some() || f.new_path.is_some() || !f.added.is_empty() {
        files.push(f);
    }
}

/// The path of a `--- `/`+++ ` line: `/dev/null` is no path; the `a/` and `b/`
/// prefixes git prints are dropped; the rest is the path as printed, spaces
/// and all.
fn diff_path(rest: &str) -> Option<String> {
    if rest == "/dev/null" {
        return None;
    }
    let mut p = rest;
    if let Some(stripped) = p.strip_prefix("a/") {
        p = stripped;
    } else if let Some(stripped) = p.strip_prefix("b/") {
        p = stripped;
    }
    if p.is_empty() {
        None
    } else {
        Some(p.to_string())
    }
}

/// The new start and the declared count of a `@@ -a,b +c,d @@` header.
/// Returns `None` for any other line.
fn hunk_bounds(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("@@ -")?;
    let (_, after) = rest.split_once(' ')?;
    let new_part = after.strip_prefix('+')?;
    let mut parts = new_part.split([',', ' ', '@']);
    let start = parts.next()?.parse::<usize>().ok()?;
    let count = parts.find_map(|p| p.parse::<usize>().ok()).unwrap_or(1);
    Some((start, count))
}

#[cfg(test)]
#[path = "diff_tests.rs"]
mod diff_tests;
