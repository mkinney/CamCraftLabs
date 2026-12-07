//! Attachments of a slash command: find it in the request, check its size and host, download
//! it into memory. Nothing here writes a file; the bytes live in a `Vec` that the caller drops
//! after the answer. Rules from CamCraftLabs#44 (attachments are not kept). Our own code.

use serde_json::Value;

use crate::reply::{Reply, opt_str};

/// Discord serves attachments only from these hosts; nothing else is fetched.
pub const HOSTS: [&str; 2] = ["cdn.discordapp.com", "media.discordapp.net"];

/// Downloads an attachment into memory. The real downloader is `https::HttpsFetch`;
/// tests give the bot their own.
pub trait Fetch: Send + Sync {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String>;
}

/// An attachment as the request describes it. Nothing is downloaded yet.
#[derive(Debug, Clone)]
pub struct Located {
    pub url: String,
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
        url: url.to_string(),
        name,
    })
}

/// Downloads the attachment, and checks the real length again (the size in the request is
/// the sender's word).
pub fn download(fetcher: &dyn Fetch, at: &Located, max: usize) -> Result<Vec<u8>, Reply> {
    match fetcher.fetch(&at.url, max) {
        Ok(b) if b.len() <= max => Ok(b),
        Ok(_) => Err(Reply::new(format!(
            "The file is too large; the limit is {max} bytes."
        ))),
        Err(e) => Err(Reply::new(format!("I could not read the attachment: {e}."))),
    }
}
