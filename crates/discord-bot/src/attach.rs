//! Attachments of a slash command: find them in the request, check their size and host, and
//! read their bytes. The HTTP path downloads an attachment from Discord's hosts into memory;
//! the `answer` mode (CamCraftLabs#167) reads the local file that the caller downloaded.
//! Nothing here writes a file; the bytes live in a `Vec` that the caller drops after the
//! answer. Rules from CamCraftLabs#44 (attachments are not kept) and #379 (the size is checked
//! before the read). Our own code.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::reply::{Reply, opt_str};

/// Discord serves attachments only from these hosts; nothing else is fetched.
pub const HOSTS: [&str; 2] = ["cdn.discordapp.com", "media.discordapp.net"];

/// Downloads an attachment into memory. The real downloader is `https::HttpsFetch`;
/// tests give the bot their own.
pub trait Fetch: Send + Sync {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String>;
}

/// Where the bytes of a file option come from.
#[derive(Debug, Clone)]
pub enum Source {
    /// An attachment of a Discord request, at its URL on Discord's hosts.
    Url(String),
    /// A local file that the caller downloaded (the `answer` mode, CamCraftLabs#167).
    File(PathBuf),
}

/// A file option as the request describes it. Nothing is read yet.
#[derive(Debug, Clone)]
pub struct Located {
    pub source: Source,
    /// The file name, cut to plain characters (safe to show).
    pub name: String,
}

/// True when `url` is `https` (or `http` when `https_only` is false, for local tests) and its
/// whole host, with the port, is one of `hosts`. A user name in the URL makes the host differ.
pub fn host_ok(url: &str, hosts: &[&str], https_only: bool) -> bool {
    let rest = match url.strip_prefix("https://") {
        Some(r) => r,
        None if !https_only => url.strip_prefix("http://").unwrap_or(""),
        None => "",
    };
    rest.split(['/', '?', '#'])
        .next()
        .is_some_and(|h| hosts.contains(&h))
}

/// The file name with only letters, digits, `.`, `_` and `-`, at most 60 characters.
pub fn plain(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(60)
        .collect()
}

/// Finds the attachment that option `file` points at and checks its size (from the request)
/// and its host. The answer for the caller is the error.
pub fn locate(data: &Value, options: &[Value], max: usize) -> Result<Located, Reply> {
    let Some(id) = opt_str(options, "file") else {
        return Err(Reply::new("Attach a file with the `file` option."));
    };
    let att = &data["resolved"]["attachments"][id];
    let (Some(url), Some(size)) = (att["url"].as_str(), att["size"].as_u64()) else {
        return Err(Reply::new(
            "I could not find that attachment in the request.",
        ));
    };
    if size > max as u64 {
        return Err(Reply::new(format!(
            "The file is too large: {size} bytes; the limit is {max}."
        )));
    }
    if !host_ok(url, &HOSTS, true) {
        return Err(Reply::new(
            "I only read attachments that Discord itself hosts.",
        ));
    }
    let name = att["filename"].as_str().map_or(String::new(), plain);
    Ok(Located {
        source: Source::Url(url.to_string()),
        name,
    })
}

/// The path of the `file` option of the `answer` mode. The input validation of `App::answer`
/// has checked that a `file` option carries a text `path`; this is the same key read again.
fn file_path(options: &[Value]) -> Option<&Path> {
    options.iter().find(|o| o["name"] == "file")?["path"]
        .as_str()
        .map(Path::new)
}

/// Finds the local file that option `file` names and checks its size before it is read
/// (CamCraftLabs#379): a huge file is refused, not read. The answer for the caller is the
/// error. Only the `answer` mode uses this (CamCraftLabs#167); the HTTP path never reads a
/// local file.
pub fn locate_local(options: &[Value], max: usize) -> Result<Located, Reply> {
    let Some(path) = file_path(options) else {
        return Err(Reply::new("Attach a file with the `file` option."));
    };
    let size = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        // A pipe, a device or a directory would hold the reader, so it is refused here and
        // again at the read (CamCraftLabs#167: no hang).
        Ok(_) => {
            return Err(Reply::new(
                "I could not read the attachment: it is not a plain file.",
            ));
        }
        Err(e) => return Err(Reply::new(format!("I could not read the attachment: {e}."))),
    };
    if size > max as u64 {
        return Err(Reply::new(format!(
            "The file is too large: {size} bytes; the limit is {max}."
        )));
    }
    let name = path
        .file_name()
        .map_or(String::new(), |n| plain(&n.to_string_lossy()));
    Ok(Located {
        source: Source::File(path.to_path_buf()),
        name,
    })
}

/// Reads the bytes of the file option, and checks the real length again (the size found at
/// `locate` is the sender's word, or the file system's word at that moment).
pub fn download(fetcher: &dyn Fetch, at: &Located, max: usize) -> Result<Vec<u8>, Reply> {
    match &at.source {
        Source::Url(url) => match fetcher.fetch(url, max) {
            Ok(b) if b.len() <= max => Ok(b),
            Ok(_) => Err(Reply::new(format!(
                "The file is too large; the limit is {max} bytes."
            ))),
            Err(e) => Err(Reply::new(format!("I could not read the attachment: {e}."))),
        },
        Source::File(path) => read_local(path, max),
    }
}

/// Reads a local file up to `max` bytes. The file is checked again before the read, so that
/// nothing that can hold the reader is ever read; a file that changes between the check and
/// the read is read only up to its limit, because the read is capped.
fn read_local(path: &Path, max: usize) -> Result<Vec<u8>, Reply> {
    let too_large = |n: u64| {
        Reply::new(format!(
            "The file is too large: {n} bytes; the limit is {max}."
        ))
    };
    let Ok(meta) = std::fs::metadata(path) else {
        return Err(Reply::new(
            "I could not read the attachment: it is not there.",
        ));
    };
    if !meta.is_file() {
        return Err(Reply::new(
            "I could not read the attachment: it is not a plain file.",
        ));
    }
    if meta.len() > max as u64 {
        return Err(too_large(meta.len()));
    }
    let opened = (|| -> Result<Vec<u8>, String> {
        let f = File::open(path).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        f.take(max as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(|e| e.to_string())?;
        Ok(buf)
    })();
    match opened {
        Ok(b) if b.len() <= max => Ok(b),
        Ok(b) => Err(too_large(b.len() as u64)),
        Err(e) => Err(Reply::new(format!("I could not read the attachment: {e}."))),
    }
}
