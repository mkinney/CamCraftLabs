//! Reads a pull request with the `gh` CLI, as an external program (the way the
//! pilot runs rs274): `gh api` for the pull request, its files list and each
//! file's new version, `gh pr diff` for the patch, `git remote` for the
//! repository of the working directory. Every call is a GET; pr-lint never
//! posts. Original design.

use serde::Deserialize;

use crate::{Pull, Status};

/// One file as the GitHub files list reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhFile {
    pub status: Status,
    pub path: String,
    /// The path before a rename; `None` otherwise.
    pub old_path: Option<String>,
}

/// Runs `gh` with the arguments and returns its standard output.
pub fn run_gh(args: &[String]) -> Result<Vec<u8>, String> {
    let out = std::process::Command::new("gh")
        .args(args)
        .output()
        .map_err(|e| format!("gh: {e} (is the gh CLI installed and logged in?)"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(format!("gh {}: {err}", args.join(" ")))
    }
}

/// The pull request itself: number, title, body, state and head sha.
pub fn pull(repo: &str, number: u64) -> Result<Pull, String> {
    let args = vec!["api".to_string(), format!("repos/{repo}/pulls/{number}")];
    let out = run_gh(&args)?;
    let text = utf8(out, "pull")?;
    let j: PullJson =
        serde_json::from_str(&text).map_err(|e| format!("gh api pull {number} in {repo}: {e}"))?;
    Ok(Pull {
        number: Some(j.number),
        title: j.title,
        body: j.body.unwrap_or_default(),
        state: j.state,
        head: j.head.sha,
    })
}

#[derive(Deserialize)]
struct PullJson {
    number: u64,
    title: String,
    body: Option<String>,
    state: String,
    head: HeadJson,
}

#[derive(Deserialize)]
struct HeadJson {
    sha: String,
}

/// The files the pull request changes, in the order GitHub lists them.
pub fn files(repo: &str, number: u64) -> Result<Vec<GhFile>, String> {
    let mut out = Vec::new();
    let mut page = 1u32;
    loop {
        let args = vec![
            "api".to_string(),
            format!("repos/{repo}/pulls/{number}/files?per_page=100&page={page}"),
        ];
        let text = utf8(run_gh(&args)?, "files")?;
        let batch: Vec<FileJson> = serde_json::from_str(&text)
            .map_err(|e| format!("gh api files of pull {number} in {repo}: {e}"))?;
        let last = batch.len() < 100;
        out.extend(batch.into_iter().filter_map(gh_file));
        if last {
            return Ok(out);
        }
        page += 1;
    }
}

#[derive(Deserialize)]
struct FileJson {
    filename: String,
    status: String,
    #[serde(default)]
    previous_filename: Option<String>,
}

fn gh_file(f: FileJson) -> Option<GhFile> {
    let status = match f.status.as_str() {
        "added" => Status::Added,
        "removed" => Status::Deleted,
        "renamed" | "copied" => Status::Renamed,
        "modified" | "changed" => Status::Modified,
        _ => return None,
    };
    Some(GhFile {
        status,
        path: f.filename,
        old_path: f.previous_filename,
    })
}

/// The patch of the pull request, as `gh pr diff` prints it.
pub fn diff(repo: &str, number: u64) -> Result<String, String> {
    let args = vec![
        "pr".to_string(),
        "diff".to_string(),
        number.to_string(),
        "--repo".to_string(),
        repo.to_string(),
    ];
    utf8(run_gh(&args)?, "diff")
}

/// The new version of one file at `sha`, or `None` when GitHub does not have
/// it (a path that is gone, or binary content that is not text).
pub fn content(repo: &str, path: &str, sha: &str) -> Result<Option<String>, String> {
    let args = vec![
        "api".to_string(),
        "--header".to_string(),
        "Accept: application/vnd.github.raw".to_string(),
        format!("repos/{repo}/contents/{}?ref={sha}", encode_path(path)),
    ];
    match run_gh(&args) {
        Ok(out) => Ok(String::from_utf8(out).ok()),
        Err(e) if is_not_found(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// True for the error of a `gh api` call that found nothing (HTTP 404).
fn is_not_found(err: &str) -> bool {
    err.contains("HTTP 404") || err.contains("Not Found")
}

/// The repository (`owner/name`) of the `origin` remote of the working
/// directory, for https and ssh URLs with or without the `.git` suffix.
pub fn repo_from_origin() -> Result<String, String> {
    let url = std::process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !url.status.success() {
        let err = String::from_utf8_lossy(&url.stderr).trim().to_string();
        return Err(format!(
            "git remote get-url origin: {err}; pass --repo owner/name"
        ));
    }
    let url = String::from_utf8_lossy(&url.stdout).trim().to_string();
    parse_repo(&url).ok_or_else(|| {
        format!("cannot read the repository from the origin URL `{url}`; pass --repo owner/name")
    })
}

/// The `owner/name` of a GitHub URL, or `None` when it is not one.
pub fn parse_repo(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("http://github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))
        .or_else(|| url.strip_prefix("ssh://git@github.com/"))?;
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let mut parts = rest.split('/');
    let owner = parts.next()?;
    let name = parts.next()?;
    if parts.next().is_none() && !owner.is_empty() && !name.is_empty() {
        Some(format!("{owner}/{name}"))
    } else {
        None
    }
}

fn utf8(out: Vec<u8>, what: &str) -> Result<String, String> {
    String::from_utf8(out).map_err(|e| format!("gh {what}: output is not valid UTF-8: {e}"))
}

/// Percent-encodes a repository path for the contents API: every byte outside
/// the unreserved set becomes `%XX`. Slashes stay, so nested paths work.
fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'/' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
#[path = "gh_tests.rs"]
mod gh_tests;
