//! Checks a published GitHub release the way SolidCraft reads it (SolidCraft
//! `docs/plugins.md`, Installing and Updates, read 2026-12-10): a stable
//! release (not a draft or pre-release), a version tag, exactly one `.zip`
//! among its files, named `<id>.zip` or `<id>-<version>.zip`, with a sha256
//! digest that GitHub lists and that equals the zip that was tested; and, for
//! the update check, the repository's latest release. Input is the reply of
//! `gh release view <tag> --json tagName,isDraft,isPrerelease,assets`.
//! The release workflow checks twice: the draft before it is published (so a
//! release SolidCraft cannot use never goes public), then the published one.
//! Original code.

use crate::version::Version;
use crate::{Error, fail};
use serde_json::Value;

/// What the release must hold.
pub struct Expect<'a> {
    pub id: &'a str,
    pub version: Version,
    /// Lower-case hex SHA-256 of the zip that passed the plugin test.
    pub sha256: &'a str,
    /// The tag GitHub reports as the repository's latest release, if asked.
    pub latest_tag: Option<&'a str>,
    /// Check the draft that is about to be published: it must still be a
    /// draft, and "latest" is not checked yet (a draft is never the latest).
    pub draft: bool,
}

/// Checks the release; on success returns the asset name.
pub fn check(release_json: &str, want: &Expect) -> Result<String, Error> {
    let v: Value = serde_json::from_str(release_json)
        .map_err(|e| Error(format!("the release reply is not JSON: {e}")))?;
    let tag = v
        .get("tagName")
        .and_then(Value::as_str)
        .ok_or_else(|| Error("the release reply has no tagName".into()))?;
    let mut problems = Vec::new();

    let is_draft = v.get("isDraft").and_then(Value::as_bool);
    if want.draft {
        if want.latest_tag.is_some() {
            return fail("a draft is never the latest release: check `latest` after publishing");
        }
        if is_draft != Some(true) {
            problems.push("the release is not a draft (or the reply does not say); it must stay a draft until it is checked".to_string());
        }
    } else if is_draft != Some(false) {
        problems.push("the release is a draft (or the reply does not say); SolidCraft installs only published releases".to_string());
    }
    if v.get("isPrerelease").and_then(Value::as_bool) != Some(false) {
        problems.push("the release is a pre-release (or the reply does not say); SolidCraft installs and offers only stable releases".to_string());
    }
    match Version::from_tag(tag) {
        Ok(t) if t == want.version => {}
        Ok(t) => problems.push(format!(
            "tag `{tag}` is {t}, the plugin is {}",
            want.version
        )),
        Err(e) => problems.push(e.0),
    }

    let assets = v
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| Error("the release reply has no assets list".into()))?;
    let zips: Vec<&Value> = assets
        .iter()
        .filter(|a| {
            a.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| n.to_ascii_lowercase().ends_with(".zip"))
        })
        .collect();
    let mut asset_name = String::new();
    match zips.as_slice() {
        [one] => {
            let name = one.get("name").and_then(Value::as_str).unwrap_or_default();
            asset_name = name.to_string();
            let short = format!("{}.zip", want.id);
            let long = format!("{}-{}.zip", want.id, want.version);
            if name != short && name != long {
                problems.push(format!(
                    "the zip is named `{name}`; the update check looks for `{short}` or `{long}`"
                ));
            }
            match one.get("digest").and_then(Value::as_str) {
                Some(d) if d.strip_prefix("sha256:") == Some(want.sha256) => {}
                Some(d) => problems.push(format!(
                    "GitHub lists `{d}` for `{name}`, but the tested zip is sha256:{}",
                    want.sha256
                )),
                None => problems.push(format!(
                    "GitHub lists no sha256 digest for `{name}`; SolidCraft refuses a download it cannot check"
                )),
            }
        }
        [] => problems.push("the release has no .zip file".to_string()),
        many => problems.push(format!(
            "the release has {} .zip files; SolidCraft needs exactly one",
            many.len()
        )),
    }

    if let Some(latest) = want.latest_tag
        && latest != tag
    {
        problems.push(format!(
            "the repository's latest release is `{latest}`, not `{tag}`; the update check offers only the latest release"
        ));
    }

    if problems.is_empty() {
        Ok(asset_name)
    } else {
        fail(format!(
            "release `{tag}` would not install or update in SolidCraft:\n- {}",
            problems.join("\n- ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "ab12";

    fn reply(tag: &str, draft: bool, pre: bool, assets: Value) -> String {
        serde_json::json!({"tagName": tag, "isDraft": draft, "isPrerelease": pre, "assets": assets})
            .to_string()
    }

    fn zip(name: &str, digest: Option<&str>) -> Value {
        match digest {
            Some(d) => serde_json::json!({"name": name, "digest": d, "size": 10}),
            None => serde_json::json!({"name": name, "size": 10}),
        }
    }

    fn want(latest: Option<&'static str>) -> Expect<'static> {
        Expect {
            id: "machinability",
            version: Version::parse("1.2.3").unwrap(),
            sha256: SHA,
            latest_tag: latest,
            draft: false,
        }
    }

    #[test]
    fn a_draft_is_checked_before_it_is_published() {
        let assets = serde_json::json!([zip("machinability-1.2.3.zip", Some("sha256:ab12"))]);
        let draft = Expect {
            draft: true,
            ..want(None)
        };
        assert!(check(&reply("v1.2.3", true, false, assets.clone()), &draft).is_ok());
        // Already public, or the reply does not say: refused.
        let e = check(&reply("v1.2.3", false, false, assets.clone()), &draft).unwrap_err();
        assert!(e.0.contains("not a draft"), "{e}");
        let silent = serde_json::json!({"tagName": "v1.2.3", "isPrerelease": false, "assets": assets.clone()});
        assert!(check(&silent.to_string(), &draft).is_err());
        // Every other rule still holds for the draft.
        let wrong = serde_json::json!([zip("machinability-1.2.3.zip", Some("sha256:ffff"))]);
        let e = check(&reply("v1.2.3", true, false, wrong), &draft).unwrap_err();
        assert!(e.0.contains("tested zip"), "{e}");
        assert!(check(&reply("v1.2.3", true, true, assets.clone()), &draft).is_err());
        // "latest" cannot be asked of a draft.
        let both = Expect {
            draft: true,
            ..want(Some("v1.2.3"))
        };
        assert!(check(&reply("v1.2.3", true, false, assets), &both).is_err());
    }

    #[test]
    fn a_good_release_passes() {
        let r = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([
                zip("machinability-1.2.3.zip", Some("sha256:ab12")),
                zip("NOTES.txt", None)
            ]),
        );
        assert_eq!(
            check(&r, &want(Some("v1.2.3"))).unwrap(),
            "machinability-1.2.3.zip"
        );
        let short = reply(
            "1.2.3",
            false,
            false,
            serde_json::json!([zip("machinability.zip", Some("sha256:ab12"))]),
        );
        assert!(check(&short, &want(None)).is_ok());
    }

    #[test]
    fn draft_prerelease_and_wrong_tag_are_refused() {
        let assets = serde_json::json!([zip("machinability.zip", Some("sha256:ab12"))]);
        let e = check(&reply("v1.2.3", true, false, assets.clone()), &want(None)).unwrap_err();
        assert!(e.0.contains("draft"), "{e}");
        let e = check(&reply("v1.2.3", false, true, assets.clone()), &want(None)).unwrap_err();
        assert!(e.0.contains("pre-release"), "{e}");
        let e = check(&reply("v1.2.4", false, false, assets.clone()), &want(None)).unwrap_err();
        assert!(e.0.contains("1.2.4"), "{e}");
        assert!(check(&reply("v1.2.3-rc.1", false, false, assets), &want(None)).is_err());
    }

    #[test]
    fn exactly_one_well_named_zip_with_the_tested_digest() {
        let none = reply("v1.2.3", false, false, serde_json::json!([]));
        assert!(check(&none, &want(None)).unwrap_err().0.contains("no .zip"));
        let two = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([
                zip("machinability.zip", Some("sha256:ab12")),
                zip("src.ZIP", None)
            ]),
        );
        assert!(
            check(&two, &want(None))
                .unwrap_err()
                .0
                .contains("exactly one")
        );
        let named = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([zip("plugin.zip", Some("sha256:ab12"))]),
        );
        assert!(
            check(&named, &want(None))
                .unwrap_err()
                .0
                .contains("machinability-1.2.3.zip")
        );
        let wrong = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([zip("machinability.zip", Some("sha256:ffff"))]),
        );
        assert!(
            check(&wrong, &want(None))
                .unwrap_err()
                .0
                .contains("tested zip")
        );
        let missing = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([zip("machinability.zip", None)]),
        );
        assert!(
            check(&missing, &want(None))
                .unwrap_err()
                .0
                .contains("no sha256")
        );
    }

    #[test]
    fn the_release_must_be_the_latest() {
        let r = reply(
            "v1.2.3",
            false,
            false,
            serde_json::json!([zip("machinability.zip", Some("sha256:ab12"))]),
        );
        let e = check(&r, &want(Some("v2.0.0"))).unwrap_err();
        assert!(e.0.contains("latest"), "{e}");
    }

    #[test]
    fn a_broken_reply_is_an_error() {
        assert!(check("not json", &want(None)).is_err());
        assert!(check("{}", &want(None)).is_err());
        assert!(check(r#"{"tagName":"v1.2.3"}"#, &want(None)).is_err());
    }
}
