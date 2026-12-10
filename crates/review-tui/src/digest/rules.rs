//! The wait rules of the maintainer digest as data: a port of
//! `cli/src/digest_rules.rs` of `coor digest` (NeoTech/agent-swarm#351, commit
//! 3081f9d0, Apache-2.0). The built-in profile is `data/digest-camcraft.toml`,
//! a byte-identical copy of the upstream `schema/digest-camcraft.toml` (blob
//! 68d0df34), which mirrors NeoTech/Camcraft docs/process/merge.md.
//! Changed from upstream: plain `String` errors in place of `CoorError`.

use serde::Deserialize;

/// The built-in profile (NeoTech/Camcraft), as upstream ships it.
pub const CAMCRAFT_RULES: &str = include_str!("../../data/digest-camcraft.toml");
/// The format version that this port reads.
pub const RULES_VERSION: u32 = 1;
/// The largest rules file that is read.
pub const MAX_RULES_BYTES: usize = 64 * 1024;

/// The wait rules of one repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DigestRules {
    pub version: u32,
    /// The account whose `Maintainer:` line counts.
    pub maintainer: String,
    /// The decisions of a `Maintainer:` line that approve a merge of that
    /// head (the whole decision field, any case).
    #[serde(default)]
    pub merge_decisions: Vec<String>,
    #[serde(default)]
    pub wait_labels: Vec<String>,
    #[serde(default)]
    pub block_labels: Vec<String>,
    pub priorities: Vec<String>,
    /// The priority label that waits for the maintainer's word.
    pub p1: Option<String>,
    pub p1_reviews: u32,
    pub reviews: u32,
    #[serde(default)]
    pub safety_paths: Vec<String>,
    #[serde(default)]
    pub safety_words: Vec<String>,
    #[serde(default)]
    pub maintainer_paths: Vec<String>,
    pub process_marker: Option<String>,
    #[serde(default)]
    pub outside_waits: bool,
}

/// Parses and checks a rules file. `what` names it in an error.
pub fn parse(text: &str, what: &str) -> Result<DigestRules, String> {
    if text.len() > MAX_RULES_BYTES {
        return Err(format!(
            "the digest rules ({what}) are larger than {MAX_RULES_BYTES} bytes"
        ));
    }
    let rules: DigestRules = toml::from_str(text)
        .map_err(|e| format!("the digest rules ({what}) are not valid: {e}"))?;
    if rules.version != RULES_VERSION {
        return Err(format!(
            "the digest rules ({what}) have version {}; this reads version {RULES_VERSION}",
            rules.version
        ));
    }
    if rules.maintainer.trim().is_empty() {
        return Err(format!(
            "the digest rules ({what}) name no maintainer account"
        ));
    }
    if rules.reviews == 0 || rules.p1_reviews == 0 || rules.reviews > 9 || rules.p1_reviews > 9 {
        return Err(format!(
            "the digest rules ({what}) need reviews and p1_reviews from 1 to 9"
        ));
    }
    let empty = |list: &[String]| list.iter().any(|item| item.trim().is_empty());
    if empty(&rules.safety_paths)
        || empty(&rules.safety_words)
        || empty(&rules.maintainer_paths)
        || empty(&rules.priorities)
        || empty(&rules.merge_decisions)
    {
        return Err(format!(
            "the digest rules ({what}) have an empty path, word, label or decision"
        ));
    }
    Ok(rules)
}

/// The built-in Camcraft profile.
pub fn camcraft() -> Result<DigestRules, String> {
    parse(CAMCRAFT_RULES, "built-in profile")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_profile_reads() {
        let r = camcraft().unwrap();
        assert_eq!(r.maintainer, "NeoTech");
        assert_eq!((r.reviews, r.p1_reviews), (1, 2));
        assert_eq!(r.p1.as_deref(), Some("P1"));
        assert!(r.safety_paths.contains(&"crates/post/".to_string()));
        assert!(r.outside_waits);
    }

    #[test]
    fn bad_rules_are_refused() {
        for (text, want) in [
            ("version = 9", "not valid"),
            (
                &CAMCRAFT_RULES.replace("version = 1", "version = 2"),
                "version 2",
            ),
            (
                &CAMCRAFT_RULES.replace("maintainer = \"NeoTech\"", "maintainer = \" \""),
                "no maintainer",
            ),
            (
                &CAMCRAFT_RULES.replace("reviews = 1", "reviews = 0"),
                "from 1 to 9",
            ),
            (
                &CAMCRAFT_RULES.replace("\"gouge\"", "\"\""),
                "empty path, word",
            ),
            (&format!("{CAMCRAFT_RULES}\nunknown_key = 1\n"), "not valid"),
        ] {
            let e = parse(text, "t").unwrap_err();
            assert!(e.contains(want), "{e}");
        }
        let big = "#".repeat(MAX_RULES_BYTES + 1);
        assert!(parse(&big, "t").unwrap_err().contains("larger"));
    }
}
