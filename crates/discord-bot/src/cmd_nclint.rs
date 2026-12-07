//! `/nclint <file> <control>`: lints an attached G-code program with the `nc-lint` rule set
//! of the control, answers with the findings in the CamCraftLabs#34 form (what, why, source,
//! suggestions). The attachment is processed in memory and dropped; nothing is written to
//! disk. Our own code.

use std::collections::BTreeMap;
use std::path::Path;

use nc_lint::{RuleSet, lint};
use serde_json::Value;

use crate::reply::{ADVICE, Reply, opt_bool, opt_str};

/// Largest attachment accepted, in bytes (posted programs are text; this is generous).
pub const MAX_BYTES: usize = 200_000;
/// Findings shown in one answer; the rest are counted.
const MAX_SHOWN: usize = 5;
/// Discord serves attachments only from these hosts; nothing else is fetched.
const HOSTS: [&str; 2] = ["cdn.discordapp.com", "media.discordapp.net"];

/// Downloads an attachment. The real downloader is not part of this build (see the PR);
/// tests give the bot their own.
pub trait Fetch: Send + Sync {
    fn fetch(&self, url: &str, max: usize) -> Result<Vec<u8>, String>;
}

/// The rule sets of `rules/`, by control id.
#[derive(Default)]
pub struct Rules(pub BTreeMap<String, RuleSet>);

impl Rules {
    pub fn load(dir: &Path) -> Result<Self, String> {
        let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut map = BTreeMap::new();
        for entry in rd {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.extension().is_some_and(|x| x == "toml") {
                let text =
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let set = RuleSet::from_toml(&text).map_err(|e| format!("{}: {e}", p.display()))?;
                map.insert(set.control.clone(), set);
            }
        }
        Ok(Self(map))
    }
}

/// Header words that mark a program of another CAM product. The bot does not read such
/// output (clean room); it only looks for these words in the first part of the file.
const OTHER_CAM: [&str; 3] = ["fusion", "hsmworks", "autodesk"];

fn from_other_cam(text: &str) -> bool {
    let head: String = text
        .chars()
        .take(4096)
        .collect::<String>()
        .to_ascii_lowercase();
    OTHER_CAM.iter().any(|w| head.contains(w))
}

fn host_ok(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|r| r.split(['/', '?', '#']).next())
        .is_some_and(|h| HOSTS.contains(&h))
}

fn plain(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(60)
        .collect()
}

pub fn run(rules: &Rules, fetcher: &dyn Fetch, data: &Value, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let (Some(control), Some(id)) = (opt_str(options, "control"), opt_str(options, "file")) else {
        return Reply::new(
            "Attach a program and pick a control: `/nclint file:<program> control:<control>`.",
        );
    };
    let Some(set) = rules.0.get(control) else {
        let known: Vec<&str> = rules.0.keys().map(String::as_str).collect();
        return Reply::new(format!(
            "No lint rules for `{control}` yet. Controls with rules: {}.",
            known.join(", ")
        ));
    };
    let att = &data["resolved"]["attachments"][id];
    let (Some(url), Some(size)) = (att["url"].as_str(), att["size"].as_u64()) else {
        return Reply::new("I could not find that attachment in the request.");
    };
    if size > MAX_BYTES as u64 {
        return Reply::new(format!(
            "The file is too large: {size} bytes; the limit is {MAX_BYTES}."
        ));
    }
    if !host_ok(url) {
        return Reply::new("I only read attachments that Discord itself hosts.");
    }
    let bytes = match fetcher.fetch(url, MAX_BYTES) {
        Ok(b) if b.len() <= MAX_BYTES => b,
        Ok(_) => {
            return Reply::new(format!(
                "The file is too large; the limit is {MAX_BYTES} bytes."
            ));
        }
        Err(e) => return Reply::new(format!("I could not read the attachment: {e}.")),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Reply::new("The file is not text. I check NC programs (plain text) only.");
    };
    if text.contains('\0') {
        return Reply::new("The file is not text. I check NC programs (plain text) only.");
    }
    if from_other_cam(&text) {
        return Reply::new(
            "I check programs that CamCraft posted. This one names another CAM product in its header, \
             so I did not read it further, and I did not keep it.",
        );
    }
    let name = att["filename"].as_str().map_or("program.nc".into(), plain);
    let mut shared: Vec<_> = lint(&text, set)
        .iter()
        .map(|f| f.to_shared(&name))
        .collect();
    shared.sort_by_key(|f| f.severity);
    let total = shared.len();
    let mut out = if total == 0 {
        format!(
            "`{name}` on **{}**: no findings from {} rules. That is not a proof that the program is safe.\n",
            set.title,
            set.rules.len()
        )
    } else {
        shared.truncate(MAX_SHOWN);
        let mut s = format!(
            "`{name}` on **{}**: {total} finding(s), most serious first.\n",
            set.title
        );
        s.push_str(&findings::render_markdown(&shared));
        if total > MAX_SHOWN {
            s.push_str(&format!("... and {} more.\n", total - MAX_SHOWN));
        }
        s
    };
    out.push_str("The file was checked in memory and was not kept.\n");
    out.push_str(ADVICE);
    Reply::new(out).visible(public)
}
