//! `/support <post> [feature]`: the support tier of a CamCraft post, from the accepted report
//! rows in `data/support` (CamCraftLabs#39). The tier rule is the one of `support/supportlib.py`
//! `tier_for`, written again here; a test runs both and compares. The open help asks of #40
//! are not merged, so they are not shown. Our own code.

use std::path::Path;

use serde_json::Value;

use crate::reply::{ADVICE, Reply, opt_bool, opt_str};

/// From worse to better; the same order as `TIER_ORDER` in `support/supportlib.py`.
const TIER_ORDER: [&str; 6] = ["Borked", "Bronze", "Silver", "Gold", "Platinum", "Native"];
/// The features of the report form (`FEATURES` in `support/supportlib.py`).
pub const FEATURES: [&str; 12] = [
    "3-axis-contour",
    "3d",
    "drill",
    "tap",
    "probe",
    "4-axis",
    "5-axis",
    "turning",
    "wire-2-axis",
    "wire-taper",
    "plasma",
    "other",
];

/// One accepted report row, reduced to what the tier needs.
#[derive(Debug, Clone)]
pub struct Row {
    pub post: String,
    pub feature: String,
    pub tier: String,
    pub older: bool,
}

#[derive(Default)]
pub struct Support {
    pub posts: Vec<String>,
    pub rows: Vec<Row>,
    /// Post name and the state of its nc-lint check (`pass`, `findings`), when recorded.
    pub lint: Vec<(String, String)>,
}

fn table(path: &Path) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse().map_err(|e| format!("{}: {e}", path.display()))
}

fn text(v: &toml::Value, key: &str) -> String {
    v.get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

impl Support {
    pub fn load(root: &Path) -> Result<Self, String> {
        let dir = root.join("data/support");
        let list = |t: &toml::Table, key: &str| {
            t.get(key)
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default()
        };
        let posts = list(&table(&dir.join("posts.toml"))?, "post")
            .iter()
            .map(|p| text(p, "name"))
            .collect();
        let rows = list(&table(&dir.join("support.toml"))?, "report")
            .iter()
            .map(|r| Row {
                post: text(r, "post"),
                feature: text(r, "feature"),
                tier: text(r, "tier"),
                older: r
                    .get("older_post")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false),
            })
            .collect();
        let lint = list(&table(&dir.join("software-checks.toml"))?, "post")
            .iter()
            .filter_map(|p| {
                Some((
                    text(p, "name"),
                    p.get("nc_lint")?.get("state")?.as_str()?.to_string(),
                ))
            })
            .collect();
        Ok(Self { posts, rows, lint })
    }

    /// The tier of one feature of one post: the worst tier among current rows that set one,
    /// `Pending` when none does. Older-post rows and Pending rows set nothing.
    pub fn tier(&self, post: &str, feature: &str) -> (&'static str, usize) {
        let mine = self
            .rows
            .iter()
            .filter(|r| r.post == post && r.feature == feature && !r.older);
        let current: Vec<&Row> = mine.collect();
        let worst = current
            .iter()
            .filter_map(|r| TIER_ORDER.iter().position(|t| *t == r.tier))
            .min();
        (worst.map_or("Pending", |i| TIER_ORDER[i]), current.len())
    }
}

pub fn run(s: &Support, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let Some(post) = opt_str(options, "post") else {
        return Reply::new("Pick a post, for example `/support post:Haas`.");
    };
    let Some(post) = s.posts.iter().find(|p| p.eq_ignore_ascii_case(post)) else {
        return Reply::new(format!(
            "No post named `{post}`. Pick one from the list that appears while you type."
        ));
    };
    let features: Vec<&str> = match opt_str(options, "feature") {
        Some(f) => FEATURES.iter().copied().filter(|x| *x == f).collect(),
        None => FEATURES.to_vec(),
    };
    if features.is_empty() {
        return Reply::new("Unknown feature. Pick one from the list.");
    }
    let mut text = format!("**{post}** post, support tier by feature\n");
    let mut pending = 0;
    for f in &features {
        let (tier, n) = s.tier(post, f);
        if tier == "Pending" && n == 0 && features.len() > 1 {
            pending += 1;
        } else {
            text.push_str(&format!("- {f}: {tier} ({n} current report(s))\n"));
        }
    }
    if pending > 0 {
        text.push_str(&format!(
            "- {pending} other feature(s): Pending (no report yet)\n"
        ));
    }
    if let Some((_, state)) = s.lint.iter().find(|(n, _)| n == post) {
        text.push_str(&format!("Software check (not a tier): nc-lint {state}.\n"));
    }
    text.push_str("Open help asks for this post: not ready yet (the help asks are merged in CamCraftLabs#40; not wired into the bot yet, CamCraftLabs#44).\n");
    text.push_str("A tier is not a safety certificate: it says what people reported for one feature of one post.\n");
    text.push_str(ADVICE);
    Reply::new(text).visible(public)
}
