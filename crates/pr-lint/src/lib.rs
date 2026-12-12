//! pr-lint: mechanical pre-review checks of one pull request (CamCraftLabs#114).
//! It reads a PR (its number, through the `gh` CLI) or a local unified diff and
//! checks the rules of this repo's AGENTS.md and docs/decisions/README.md: the
//! body names an issue, a decision file when the PR changes code, no source
//! file over 400 lines, no new forbidden API outside tests. Original design;
//! no outside source. It only reads: every call it makes is a GET, and it
//! never posts anything.

pub mod bodyref;
pub mod checks;
pub mod diff;
pub mod file_checks;
pub mod forbidden;
pub mod gh;
pub mod tree;

/// What the diff or the GitHub files list says happened to one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Added,
    Modified,
    Renamed,
    Deleted,
}

/// One file of the pull request: its change, the lines the diff adds and the
/// new version of the file when it could be read.
#[derive(Debug, Clone)]
pub struct FileChange {
    pub status: Status,
    /// The path before the change; `None` for an added file.
    pub old_path: Option<String>,
    /// The path after the change; `None` for a deleted file.
    pub new_path: Option<String>,
    /// Lines the diff adds, with their 1-based number in the new version.
    pub added: Vec<diff::AddedLine>,
    /// The greatest new-version line number any hunk reaches: a lower bound on
    /// the file's length for the size check when the content is not readable.
    pub max_new_line: usize,
    /// The new version of the file, when it could be read (from the working
    /// tree in diff mode, from the GitHub contents API in PR mode).
    pub content: Option<String>,
}

/// The pull request itself. In diff mode with a `--body-file` the number, the
/// title and the head are unknown; the body is still checked.
#[derive(Debug, Clone)]
pub struct Pull {
    pub number: Option<u64>,
    pub title: String,
    pub body: String,
    pub state: String,
    /// The full head sha.
    pub head: String,
}

/// Everything one lint run needs. `pull` is `None` in diff mode without a body
/// file: the body check is then skipped, not failed.
#[derive(Debug, Clone)]
pub struct LintInput {
    pub pull: Option<Pull>,
    pub files: Vec<FileChange>,
}

impl LintInput {
    /// A new empty input.
    pub fn new() -> Self {
        LintInput {
            pull: None,
            files: Vec::new(),
        }
    }
}

impl Default for LintInput {
    fn default() -> Self {
        Self::new()
    }
}
