//! Release versions: a tag `v1.2.3` or `1.2.3` and a manifest `version`
//! `1.2.3`, both strict `major.minor.patch` as SolidCraft's update check
//! requires (SolidCraft `docs/plugins.md`, Updates). Original code.

use crate::{Error, fail};
use std::fmt;

/// A stable `major.minor.patch` version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Version {
    /// Parses `1.2.3`: three numbers, no sign, no leading zero (other than
    /// `0` itself), no pre-release or build part.
    pub fn parse(text: &str) -> Result<Version, Error> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return fail(format!(
                "`{text}` is not a stable version: write major.minor.patch, for example 1.2.3"
            ));
        }
        let mut nums = [0u64; 3];
        for (slot, part) in nums.iter_mut().zip(&parts) {
            let digits_only = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            if !digits_only || (part.len() > 1 && part.starts_with('0')) {
                return fail(format!(
                    "`{text}` is not a stable version: `{part}` must be a number without a leading zero, and a pre-release or build suffix is not a stable release"
                ));
            }
            *slot = part
                .parse()
                .map_err(|_| Error(format!("`{part}` in `{text}` is too large")))?;
        }
        Ok(Version {
            major: nums[0],
            minor: nums[1],
            patch: nums[2],
        })
    }

    /// Parses a release tag: `v1.2.3` or `1.2.3`.
    pub fn from_tag(tag: &str) -> Result<Version, Error> {
        let bare = tag.strip_prefix('v').unwrap_or(tag);
        Version::parse(bare).map_err(|e| {
            Error(format!(
                "tag `{tag}` is not a release tag (v1.2.3 or 1.2.3): {e}"
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_with_and_without_v() {
        let v = Version::from_tag("v1.2.3").unwrap();
        assert_eq!(v.to_string(), "1.2.3");
        assert_eq!(Version::from_tag("10.0.42").unwrap().patch, 42);
    }

    #[test]
    fn refuses_what_is_not_a_stable_version() {
        for bad in [
            "1.2",
            "1.2.3.4",
            "v1.2.3-rc.1",
            "1.2.3+build",
            "01.2.3",
            "1.x.3",
            "",
            "V1.2.3",
            "vv1.2.3",
            "machinability-v1.0.0",
        ] {
            assert!(Version::from_tag(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn orders_numerically() {
        let a = Version::parse("1.9.0").unwrap();
        let b = Version::parse("1.10.0").unwrap();
        assert!(a < b);
    }
}
