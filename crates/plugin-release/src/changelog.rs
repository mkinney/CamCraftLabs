//! Release notes from the plugin repository's CHANGELOG.md: the section whose
//! heading is `## [1.2.3]` or `## 1.2.3` (optionally followed by ` - date`).
//! A release without its section is refused, so every release says what
//! changed. Original code.

use crate::version::Version;
use crate::{Error, fail};

fn heading_version(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("## ")?.trim();
    let first = rest.split_whitespace().next()?;
    Some(
        first
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(first),
    )
}

/// The notes for `version`, without the heading.
pub fn notes(changelog: &str, version: Version) -> Result<String, Error> {
    let want = version.to_string();
    let mut lines = changelog.lines();
    if !lines.any(|l| heading_version(l) == Some(want.as_str())) {
        return fail(format!(
            "CHANGELOG.md has no `## [{want}]` section; add what changed in {want} before the release"
        ));
    }
    let body: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
    let text = body.join("\n").trim().to_string();
    if text.is_empty() {
        return fail(format!("the CHANGELOG.md section for {want} is empty"));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Changelog\n\n## [Unreleased]\n\n## [1.1.0] - 2027-01-02\n\n- Faster.\n- Fix.\n\n## 1.0.0\n\nFirst release.\n";

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn finds_bracketed_and_plain_headings() {
        assert_eq!(notes(LOG, v("1.1.0")).unwrap(), "- Faster.\n- Fix.");
        assert_eq!(notes(LOG, v("1.0.0")).unwrap(), "First release.");
    }

    #[test]
    fn a_missing_or_empty_section_is_refused() {
        assert!(
            notes(LOG, v("2.0.0"))
                .unwrap_err()
                .0
                .contains("no `## [2.0.0]`")
        );
        let empty = "## [1.0.0]\n\n## [0.9.0]\n- x\n";
        assert!(notes(empty, v("1.0.0")).unwrap_err().0.contains("empty"));
        // 1.1.0 is not 1.1.00 or 11.0.
        assert!(notes("## [1.1.00]\n- x\n", v("1.1.0")).is_err());
    }
}
