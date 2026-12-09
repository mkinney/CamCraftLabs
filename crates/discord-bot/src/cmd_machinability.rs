//! `/machinability <file>`: score and findings for an attached STEP part, from the
//! `machinability` crate (CamCraftLabs#33). The job runs on a worker after the bot answered
//! "working"; the STEP text goes to the reader program on stdin and nothing is written to
//! disk. A `.solidcraft` or `.sc` design is not run on the bot host: the memory-only rule of
//! decision 44 stands until its owner answers whether the host may run uploaded designs
//! (CamCraftLabs#33, decision 33-solidcraft-input). Our own code.

use machinability::{Settings, analyze_upload};

use crate::attach::{Fetch, Located, download};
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

/// Downloads the part, analyzes it, and writes the answer. The bytes are dropped at the end.
pub fn run(fetcher: &dyn Fetch, at: &Located) -> Reply {
    let bytes = match download(fetcher, at, MAX_BYTES) {
        Ok(b) => b,
        Err(r) => return r,
    };
    let result = analyze_upload(&at.name, &bytes, &Settings::default());
    drop(bytes);
    let a = match result {
        Ok(a) => a,
        Err(e) => {
            return Reply::new(format!(
                "I could not analyze `{}`: {}. The file was not kept.",
                at.name,
                one_line(&e)
            ));
        }
    };
    let mut found = a.report.findings.clone();
    found.sort_by_key(|f| f.severity);
    let total = found.len();
    let mut out = format!(
        "`{}`: score {:.0} ({}), {} setup(s) {}. {total} finding(s), most serious first.\n",
        at.name,
        a.score,
        a.verdict,
        a.setups,
        a.setup_directions.join(" ")
    );
    found.truncate(MAX_SHOWN);
    out.push_str(&findings::render_markdown(&found));
    if total > MAX_SHOWN {
        out.push_str(&format!("... and {} more.\n", total - MAX_SHOWN));
    }
    out.push_str("The file was checked in memory and was not kept.\n");
    out.push_str(ADVICE);
    Reply::new(out)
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
