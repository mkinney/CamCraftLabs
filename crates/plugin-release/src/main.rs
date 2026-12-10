//! plugin-release command (CamCraftLabs#222): the steps of the SolidCraft
//! plugin release workflow that need checking, as subcommands. Original code.

use plugin_release::version::{Version, newer_than_released};
use plugin_release::{Error, changelog, fail, package, release};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  plugin-release version <tag>
      print the version of a release tag (v1.2.3 or 1.2.3); refuse anything else
  plugin-release newer --tag <tag> --released <tags, comma-separated, may be empty>
      refuse a tag that is not newer than every published stable release
  plugin-release package --dir <package folder> --tag <tag> --repo <owner/repo> --out <folder>
      check plugin.json against the tag and repository, write <id>-<version>.zip
      into --out and print id=, version=, asset= and sha256= lines
  plugin-release notes --changelog <CHANGELOG.md> --tag <tag>
      print the CHANGELOG.md section of that version
  plugin-release check-release --release <gh release view JSON> --zip <tested zip> --id <id> --tag <tag>
                               [--stage draft|published] [--latest-tag <tag>]
      check the release as SolidCraft's install and update read it: the draft
      before it is published (no --latest-tag), or the published release";

fn flags(args: &[String], known: &[&str]) -> Result<HashMap<String, String>, Error> {
    let mut out = HashMap::new();
    let mut it = args.iter();
    while let Some(key) = it.next() {
        let name = key.strip_prefix("--").unwrap_or_default();
        if !known.contains(&name) {
            return fail(format!("unknown argument `{key}`\n{USAGE}"));
        }
        let value = it
            .next()
            .ok_or_else(|| Error(format!("`{key}` needs a value")))?;
        if out.insert(name.to_string(), value.clone()).is_some() {
            return fail(format!("`{key}` is given twice"));
        }
    }
    Ok(out)
}

fn need<'a>(f: &'a HashMap<String, String>, name: &str) -> Result<&'a str, Error> {
    f.get(name)
        .map(String::as_str)
        .ok_or_else(|| Error(format!("`--{name}` is required\n{USAGE}")))
}

fn read(path: &str) -> Result<Vec<u8>, Error> {
    fs::read(path).map_err(|e| Error(format!("cannot read {path}: {e}")))
}

fn read_text(path: &str) -> Result<String, Error> {
    String::from_utf8(read(path)?).map_err(|_| Error(format!("{path} is not UTF-8")))
}

fn run(args: &[String]) -> Result<String, Error> {
    let Some((cmd, rest)) = args.split_first() else {
        return fail(USAGE);
    };
    match cmd.as_str() {
        "version" => match rest {
            [tag] => Ok(Version::from_tag(tag)?.to_string()),
            _ => fail(USAGE),
        },
        "newer" => {
            let f = flags(rest, &["tag", "released"])?;
            let released: Vec<&str> = need(&f, "released")?
                .split([',', '\n'])
                .filter(|t| !t.trim().is_empty())
                .collect();
            let v = newer_than_released(need(&f, "tag")?, &released)?;
            Ok(format!("ok: {v} is newer than every published release"))
        }
        "package" => {
            let f = flags(rest, &["dir", "tag", "repo", "out"])?;
            let p = package::package(
                Path::new(need(&f, "dir")?),
                need(&f, "tag")?,
                need(&f, "repo")?,
            )?;
            let out = Path::new(need(&f, "out")?);
            fs::create_dir_all(out)
                .map_err(|e| Error(format!("cannot make {}: {e}", out.display())))?;
            let path = out.join(&p.asset_name);
            fs::write(&path, &p.zip)
                .map_err(|e| Error(format!("cannot write {}: {e}", path.display())))?;
            Ok(format!(
                "id={}\nversion={}\nasset={}\nsha256={}\nfiles={}",
                p.manifest.id,
                p.manifest.version,
                p.asset_name,
                p.sha256,
                p.entries.join(",")
            ))
        }
        "notes" => {
            let f = flags(rest, &["changelog", "tag"])?;
            let v = Version::from_tag(need(&f, "tag")?)?;
            changelog::notes(&read_text(need(&f, "changelog")?)?, v)
        }
        "check-release" => {
            let f = flags(
                rest,
                &["release", "zip", "id", "tag", "latest-tag", "stage"],
            )?;
            let draft = match f.get("stage").map(String::as_str) {
                None | Some("published") => false,
                Some("draft") => true,
                Some(other) => {
                    return fail(format!(
                        "`--stage {other}`: write draft or published\n{USAGE}"
                    ));
                }
            };
            let sha = plugin_release::sha256_hex(&read(need(&f, "zip")?)?);
            let want = release::Expect {
                id: need(&f, "id")?,
                version: Version::from_tag(need(&f, "tag")?)?,
                sha256: &sha,
                latest_tag: f.get("latest-tag").map(String::as_str),
                draft,
            };
            let asset = release::check(&read_text(need(&f, "release")?)?, &want)?;
            let stage = if draft { "draft" } else { "published" };
            Ok(format!("ok ({stage}): {asset} sha256:{sha}"))
        }
        "-h" | "--help" | "help" => Ok(USAGE.to_string()),
        other => fail(format!("unknown command `{other}`\n{USAGE}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("plugin-release: {e}");
            ExitCode::FAILURE
        }
    }
}
