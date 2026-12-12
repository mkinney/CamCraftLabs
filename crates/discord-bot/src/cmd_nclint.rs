//! `/nclint <file> <control>`: lints an attached G-code program with the `nc-lint` rule set
//! of the control, answers with the findings in the CamCraftLabs#34 form (what, why, source,
//! suggestions). The file is processed in memory and dropped; nothing is written to disk (see
//! `attach`). On the HTTP route it is an attachment of Discord's hosts; on the `answer` route
//! (CamCraftLabs#167) it is the local file that the caller named in the input. Our own code.

use std::collections::BTreeMap;
use std::path::Path;

use nc_lint::{RuleSet, lint};
use serde_json::Value;

use crate::Route;
use crate::attach::{Fetch, download, locate, locate_local};
use crate::reply::{ADVICE, Reply, opt_bool, opt_str};

/// Largest attachment accepted, in bytes (posted programs are text; this is generous).
pub const MAX_BYTES: usize = 200_000;
/// Findings shown in one answer; the rest are counted.
const MAX_SHOWN: usize = 5;
/// The generated rule sets of `rules/generated/`, by control id.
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

pub fn run(
    rules: &Rules,
    fetcher: &dyn Fetch,
    data: &Value,
    options: &[Value],
    route: Route,
) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    // A file option of the `answer` route names the local file with `path`; on the HTTP route
    // it carries the attachment id in `value` (CamCraftLabs#167).
    let has_file = match route {
        Route::Http => opt_str(options, "file").is_some(),
        Route::Answer => options.iter().any(|o| o["name"] == "file"),
    };
    let (Some(control), true) = (opt_str(options, "control"), has_file) else {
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
    let located = match route {
        Route::Http => locate(data, options, MAX_BYTES),
        Route::Answer => locate_local(options, MAX_BYTES),
    };
    let at = match located {
        Ok(a) => a,
        Err(r) => return r,
    };
    let bytes = match download(fetcher, &at, MAX_BYTES) {
        Ok(b) => b,
        Err(r) => return r,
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
    let name = if at.name.is_empty() {
        "program.nc".to_string()
    } else {
        at.name
    };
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
