//! The `answer` mode of the gateway hand-off (CamCraftLabs#167): `discord-bot answer` reads
//! one interaction as JSON on stdin and prints the reply as JSON on stdout, through the same
//! command handlers as the HTTP path ([`crate::App::answer`]). CamCraft Bot, the gateway bot
//! of the test server, downloads the attachment to a temporary folder, names the local file in
//! the input, runs this program and posts the reply. There is no signature to check, no
//! listener, no queue and no follow-up: the reply is complete when the process ends, and the
//! file options read the local file with the same size limits (CamCraftLabs#379) and the same
//! time limit for a STEP part (CamCraftLabs#378). The process writes no file. Our own code.

use std::io::{Read, Write};
use std::path::Path;

use serde_json::Value;

use crate::part_check::PartCheck;
use crate::{App, Fetch};

/// Largest input read: the same cap as the HTTP request body (`crate::server`), so that
/// neither route can be fed more than this.
pub const MAX_INPUT: u64 = 1 << 20;

/// The downloader of the `answer` mode: it must never run, because the input names local
/// files and nothing is fetched from Discord. It is here so that a code path that tries to
/// download fails with a clear message instead of reaching the network.
struct NoFetch;

impl Fetch for NoFetch {
    fn fetch(&self, _url: &str, _max: usize) -> Result<Vec<u8>, String> {
        Err("the answer mode reads local files only; nothing is fetched".into())
    }
}

/// Reads the whole input and refuses more than [`MAX_INPUT`] without reading it all.
pub fn read_input(source: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    source
        .take(MAX_INPUT + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("cannot read the input: {e}"))?;
    if buf.len() as u64 > MAX_INPUT {
        return Err(format!(
            "the input is too large: more than {MAX_INPUT} bytes"
        ));
    }
    Ok(buf)
}

/// The input of [`App::answer`]: one JSON object — a command interaction (type 2) with a
/// command name, its options, and a `path` instead of an attachment on a file option. An
/// error is a plain string: the process ends with exit code 2 and a message on stderr.
pub(crate) fn parse(body: &[u8]) -> Result<Value, String> {
    let v: Value = serde_json::from_slice(body).map_err(|_| "the input is not JSON".to_string())?;
    if !v.is_object() {
        return Err("the input is not one JSON object".into());
    }
    if v["type"].as_u64() != Some(2) {
        return Err("the input is not a command interaction: its `type` is not 2".into());
    }
    if v["data"]["name"].as_str().is_none_or(str::is_empty) {
        return Err("the input has no command name (`data.name`)".into());
    }
    let empty: Vec<Value> = Vec::new();
    let opts: &[Value] = match v["data"].get("options") {
        None | Some(Value::Null) => &empty,
        Some(Value::Array(a)) => &a[..],
        Some(_) => return Err("the `options` of the input is not a list".into()),
    };
    for o in opts {
        if o["name"] == "file" {
            match o.get("path") {
                Some(p) if p.is_string() => {}
                Some(_) => return Err("the `path` of the `file` option is not text".into()),
                None => return Err("the `file` option of the input has no `path`".into()),
            }
        } else if o.get("path").is_some() {
            return Err(format!(
                "only the `file` option takes a `path` (option `{}`)",
                o["name"].as_str().unwrap_or("?")
            ));
        }
    }
    Ok(v)
}

/// `discord-bot answer [--root <repo checkout>]`: the reply of [`App::answer`] for the input
/// on stdin, as JSON on stdout.
pub fn run(root: &Path) -> Result<(), String> {
    let input = read_input(&mut std::io::stdin().lock())?;
    let app = App::load(root, None, Box::new(NoFetch))?.with_part_check(PartCheck::this_program()?);
    let reply = app.answer(&input)?;
    let text = reply.to_string();
    let mut out = std::io::stdout().lock();
    out.write_all(text.as_bytes())
        .and_then(|_| out.write_all(b"\n"))
        .and_then(|_| out.flush())
        .map_err(|e| format!("cannot write the answer: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_input_over_the_cap_is_refused() {
        let mut big = std::io::Cursor::new(vec![b'x'; (MAX_INPUT + 16) as usize]);
        let err = read_input(&mut big).unwrap_err();
        assert!(err.contains("too large"), "{err}");
        let mut small = std::io::Cursor::new(vec![b'x'; 16]);
        assert_eq!(read_input(&mut small).expect("read").len(), 16);
    }
}
