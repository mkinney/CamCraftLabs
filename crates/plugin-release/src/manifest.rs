//! The `plugin.json` fields a release depends on: `id` (the asset name),
//! `version` (must equal the tag), `updates.github` (the repository the
//! update check asks) and `min_host_version` (0.49.0 or later, the first
//! SolidCraft that reads `updates`), and the component named by
//! `runtime.module`. Field meanings from SolidCraft `docs/plugins.md`
//! (Installing, Updates, Versions), read 2026-12-10. Original code.

use crate::version::Version;
use crate::{Error, fail};
use serde_json::Value;

/// SolidCraft's cap on `plugin.json` (Installing: "a separate 128 KiB cap").
pub const MANIFEST_MAX: usize = 128 * 1024;
/// The first SolidCraft release that offers updates from `updates.github`
/// (Updates: "SolidCraft 0.49 and later"); older ones refuse the field.
pub const MIN_HOST_FOR_UPDATES: Version = Version {
    major: 0,
    minor: 49,
    patch: 0,
};

/// What the release needs from the manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub version: Version,
    pub module: String,
}

fn str_field<'a>(v: &'a Value, path: &[&str]) -> Result<&'a str, Error> {
    let mut at = v;
    for key in path {
        at = at
            .get(key)
            .ok_or_else(|| Error(format!("plugin.json has no `{}`", path.join("."))))?;
    }
    at.as_str()
        .ok_or_else(|| Error(format!("plugin.json `{}` must be a string", path.join("."))))
}

/// Our own rule for `id`, so that `<id>-<version>.zip` is a plain file name.
fn check_id(id: &str) -> Result<(), Error> {
    let ok = id.len() <= 64
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        fail(format!(
            "plugin.json `id` `{id}` must be 1 to 64 lower-case letters, digits, `-` or `_`, starting with a letter or digit"
        ))
    }
}

/// A relative path inside the package: no absolute path, `..`, `\` or hidden part.
pub fn check_rel_path(path: &str) -> Result<(), Error> {
    let bad = path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path
            .split('/')
            .any(|p| p.is_empty() || p == ".." || p.starts_with('.'));
    if bad {
        fail(format!(
            "`{path}` is not a plain relative path inside the package"
        ))
    } else {
        Ok(())
    }
}

/// The `major.minor.patch` of a host version that may carry a pre-release or
/// build suffix (Versions: "with optional prerelease or build metadata").
fn host_version(text: &str) -> Result<Version, Error> {
    let core = text.split(['-', '+']).next().unwrap_or(text);
    Version::parse(core).map_err(|e| Error(format!("plugin.json `min_host_version`: {e}")))
}

/// Reads and checks `plugin.json` for a release of `tag` from `repo` (`owner/repo`).
pub fn check(bytes: &[u8], tag: &str, repo: &str) -> Result<Manifest, Error> {
    if bytes.len() > MANIFEST_MAX {
        return fail(format!(
            "plugin.json is {} bytes; SolidCraft's cap is {MANIFEST_MAX}",
            bytes.len()
        ));
    }
    let v: Value = serde_json::from_slice(bytes)
        .map_err(|e| Error(format!("plugin.json is not JSON: {e}")))?;
    if !v.is_object() {
        return fail("plugin.json must be a JSON object");
    }
    let id = str_field(&v, &["id"])?;
    check_id(id)?;

    let tag_version = Version::from_tag(tag)?;
    let version = Version::parse(str_field(&v, &["version"])?)
        .map_err(|e| Error(format!("plugin.json `version`: {e}")))?;
    if version != tag_version {
        return fail(format!(
            "plugin.json `version` is {version} but the tag `{tag}` is {tag_version}: change one so they match"
        ));
    }

    let updates = str_field(&v, &["updates", "github"])?;
    if updates != repo {
        return fail(format!(
            "plugin.json `updates.github` is `{updates}` but this release is in `{repo}`: SolidCraft would look for updates in the wrong repository"
        ));
    }

    let min_host = host_version(str_field(&v, &["min_host_version"])?)?;
    if min_host < MIN_HOST_FOR_UPDATES {
        return fail(format!(
            "plugin.json `min_host_version` is {min_host}; `updates` needs SolidCraft {MIN_HOST_FOR_UPDATES} or later, so set at least that"
        ));
    }

    let module = str_field(&v, &["runtime", "module"])?;
    check_rel_path(module)?;
    Ok(Manifest {
        id: id.to_string(),
        version,
        module: module.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "owner/solidcraft-machinability";

    fn manifest(version: &str, updates: &str, min_host: &str) -> Vec<u8> {
        serde_json::json!({
            "id": "machinability",
            "name": "Machinability",
            "version": version,
            "min_host_version": min_host,
            "updates": {"github": updates},
            "capabilities": ["commands@0.2"],
            "runtime": {"module": "machinability.wasm", "commands": [], "entries": []}
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn a_matching_manifest_passes() {
        let m = check(&manifest("1.2.3", REPO, "0.60.0"), "v1.2.3", REPO).unwrap();
        assert_eq!(m.id, "machinability");
        assert_eq!(m.version.to_string(), "1.2.3");
        assert_eq!(m.module, "machinability.wasm");
        // A pre-release host minimum is fine; its core version is compared.
        assert!(check(&manifest("1.2.3", REPO, "0.49.0-rc.1"), "1.2.3", REPO).is_ok());
    }

    #[test]
    fn the_version_must_match_the_tag() {
        let e = check(&manifest("1.2.2", REPO, "0.60.0"), "v1.2.3", REPO).unwrap_err();
        assert!(e.0.contains("1.2.2") && e.0.contains("v1.2.3"), "{e}");
        assert!(check(&manifest("1.2", REPO, "0.60.0"), "v1.2.0", REPO).is_err());
    }

    #[test]
    fn updates_must_name_this_repository() {
        let e = check(&manifest("1.0.0", "other/repo", "0.60.0"), "v1.0.0", REPO).unwrap_err();
        assert!(e.0.contains("updates.github"), "{e}");
        let mut v: Value = serde_json::from_slice(&manifest("1.0.0", REPO, "0.60.0")).unwrap();
        v.as_object_mut().unwrap().remove("updates");
        assert!(check(v.to_string().as_bytes(), "v1.0.0", REPO).is_err());
    }

    #[test]
    fn min_host_version_must_read_updates() {
        let e = check(&manifest("1.0.0", REPO, "0.48.9"), "v1.0.0", REPO).unwrap_err();
        assert!(e.0.contains("0.49.0"), "{e}");
        let mut v: Value = serde_json::from_slice(&manifest("1.0.0", REPO, "0.60.0")).unwrap();
        v.as_object_mut().unwrap().remove("min_host_version");
        assert!(check(v.to_string().as_bytes(), "v1.0.0", REPO).is_err());
    }

    #[test]
    fn ids_and_module_paths() {
        for bad in ["", "Machinability", "-x", "a b", "a/b", "a.b"] {
            assert!(check_id(bad).is_err(), "accepted id {bad:?}");
        }
        assert!(check_id("machinability_2-x").is_ok());
        for bad in [
            "",
            "/m.wasm",
            "../m.wasm",
            "a//m.wasm",
            ".hidden/m.wasm",
            "a\\m.wasm",
        ] {
            assert!(check_rel_path(bad).is_err(), "accepted path {bad:?}");
        }
        assert!(check_rel_path("bin/m.wasm").is_ok());
    }

    #[test]
    fn not_json_and_too_large() {
        assert!(check(b"{", "v1.0.0", REPO).is_err());
        assert!(check(b"[]", "v1.0.0", REPO).is_err());
        let big = vec![b' '; MANIFEST_MAX + 1];
        assert!(check(&big, "v1.0.0", REPO).unwrap_err().0.contains("cap"));
    }
}
