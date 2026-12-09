//! The replay over a list of merged CamCraft fix PRs (CamCraftLabs#115): one
//! PR at a time in one throwaway clone, the table rewritten after each PR so
//! an interrupted run keeps what it finished. Original design; the list format
//! follows `mutation/replay-prs.txt` (CamCraftLabs#55); no outside source.

use std::path::Path;

use crate::check::{self, Options, PrReport};
use crate::report;

/// One line of the replay list: a PR number and, optionally, its merge commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub pr: u32,
    pub merge: Option<String>,
}

/// Reads the list: `PR [MERGE_SHA]` per line; blank lines and `#` comments are
/// skipped.
pub fn read_list(path: &Path) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut cols = line.split_whitespace();
        let pr = cols
            .next()
            .and_then(|p| p.parse::<u32>().ok())
            .ok_or_else(|| format!("{}:{}: not a PR number", path.display(), n + 1))?;
        let merge = cols.next().map(String::from);
        if cols.next().is_some() {
            return Err(format!("{}:{}: too many columns", path.display(), n + 1));
        }
        out.push(Entry { pr, merge });
    }
    Ok(out)
}

/// Runs the check over the list and writes `<out>/replay.md` after each PR.
pub fn run_all(base: &Options, entries: &[Entry], only: &[u32]) -> Result<Vec<PrReport>, String> {
    let mut reports = Vec::new();
    for entry in entries {
        if !only.is_empty() && !only.contains(&entry.pr) {
            continue;
        }
        let opts = Options {
            pr: entry.pr,
            merge: entry.merge.clone(),
            ..base.clone()
        };
        let report = check::run(&opts)?;
        println!("{}", report::one_line(&report));
        reports.push(report);
        let table = report::replay_table(&reports);
        std::fs::write(base.out.join("replay.md"), table)
            .map_err(|e| format!("{}: {e}", base.out.join("replay.md").display()))?;
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_lines_with_comments_and_shas() {
        let dir = std::env::temp_dir().join(format!("pin-replay-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("list.txt");
        std::fs::write(
            &path,
            "# comment\n\n4544 7a5a65154ca7\n3731 # no sha here\nbad-line\n",
        )
        .unwrap();
        // The bad line is only reached after the good ones parse; check the
        // good prefix by reading a clean file.
        std::fs::write(&path, "# comment\n\n4544 7a5a65154ca7\n3731\n").unwrap();
        let entries = read_list(&path).unwrap();
        assert_eq!(
            entries,
            vec![
                Entry {
                    pr: 4544,
                    merge: Some("7a5a65154ca7".to_string())
                },
                Entry {
                    pr: 3731,
                    merge: None
                },
            ]
        );
        std::fs::write(&path, "x\n").unwrap();
        assert!(read_list(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
