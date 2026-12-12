//! `/machinability <file>`: score and findings for an attached STEP part, from the
//! `machinability` crate (CamCraftLabs#33). The job runs on a worker after the bot answered
//! "working"; the STEP text goes to the reader program on stdin and nothing is written to
//! disk. A `.solidcraft` or `.sc` design is not run on the bot host: the memory-only rule of
//! decision 44 stands until its owner answers whether the host may run uploaded designs
//! (CamCraftLabs#33, decision 33-solidcraft-input). Our own code.

use machinability::{Settings, analyze_upload};

use crate::attach::{Fetch, Located, download};
use crate::part_check::{PartCheck, Stopped};
use crate::reply::{ADVICE, Reply};

/// Largest part accepted, in bytes (Discord's own upload limit for most servers).
pub const MAX_BYTES: usize = 10_000_000;
/// Findings shown in one answer; the rest are counted.
const MAX_SHOWN: usize = 5;

/// The checks that need no download: the file kind. A design gets its own words, as before.
pub fn check(at: &Located) -> Result<(), Reply> {
    let lower = at.name.to_ascii_lowercase();
    if lower.ends_with(".step") || lower.ends_with(".stp") {
        Ok(())
    } else if lower.ends_with(".solidcraft") || lower.ends_with(".sc") {
        Err(Reply::new(
            "I do not read `.solidcraft` or `.sc` files yet. Export the design to STEP from SolidCraft and attach that file.",
        ))
    } else {
        Err(Reply::new(
            "I check STEP parts only: attach a `.step` or `.stp` file.",
        ))
    }
}

/// Downloads the part and has it checked in a process of its own, which is killed at the time
/// limit (CamCraftLabs#378). The bytes are dropped at the end.
pub fn run(fetcher: &dyn Fetch, at: &Located, check: &PartCheck) -> Reply {
    let bytes = match download(fetcher, at, MAX_BYTES) {
        Ok(b) => b,
        Err(r) => return r,
    };
    match check.run(&at.name, bytes) {
        Ok(text) => Reply::new(text),
        Err(Stopped::Time) => Reply::new(format!(
            "I stopped the check of `{}`: it took longer than {} seconds. The file was not kept. \
             Try a simpler part, or run the `machinability` tool on your own computer.",
            at.name,
            check.limit.as_secs()
        )),
        Err(Stopped::Failed(e)) => {
            eprintln!("discord-bot: the STEP check failed: {e}");
            Reply::new(format!(
                "The check of `{}` failed inside the bot. The file was not kept.",
                at.name
            ))
        }
    }
}

/// Analyzes the part and writes the answer. This runs in the process of its own.
pub fn answer(name: &str, bytes: &[u8]) -> String {
    let a = match analyze_upload(name, bytes, &Settings::default()) {
        Ok(a) => a,
        Err(e) => {
            return format!(
                "I could not analyze `{name}`: {}. The file was not kept.",
                one_line(&e)
            );
        }
    };
    let mut found = a.report.findings.clone();
    found.sort_by_key(|f| f.severity);
    let total = found.len();
    let mut out = format!(
        "`{name}`: score {:.0} ({}), {}. {total} finding(s), most serious first.\n",
        a.score, a.verdict, a.setups_text
    );
    found.truncate(MAX_SHOWN);
    out.push_str(&findings::render_markdown(&found));
    if total > MAX_SHOWN {
        out.push_str(&format!("... and {} more.\n", total - MAX_SHOWN));
    }
    out.push_str("The file was checked in memory and was not kept.\n");
    out.push_str(ADVICE);
    out
}

/// The first line of an error, so that a long reader message does not fill the answer.
fn one_line(e: &str) -> String {
    e.lines()
        .next()
        .unwrap_or("no message")
        .chars()
        .take(200)
        .collect()
}
