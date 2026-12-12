//! `/support [post] [vendor model] [feature]`: the support tier of a CamCraft post, from the
//! accepted report rows in `data/support` (CamCraftLabs#39); the machine view is in
//! `cmd_machine`. The tier rule is the one of `support/supportlib.py` `tier_for`, written
//! again here, and so is `tiers_by_material`; tests run both and compare. The stage and the
//! open help asks of CamCraftLabs#40 come from `cmd_help`. Our own code.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::cmd_help::Help;
use crate::cmd_machine::{self, Machines, texts};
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
    /// The machine the report names; empty for a report about the control only.
    pub machine: String,
    pub feature: String,
    pub tier: String,
    pub materials: Vec<String>,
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

/// Tiers with the materials behind them, best tier first, as on the support page:
/// `Silver in aluminium: 6061; Bronze in steel: 4140`.
pub fn materials_text(by_material: &BTreeMap<&str, &'static str>) -> String {
    TIER_ORDER
        .iter()
        .rev()
        .filter_map(|t| {
            let mats: Vec<&str> = by_material
                .iter()
                .filter(|(_, tier)| *tier == t)
                .map(|(m, _)| *m)
                .collect();
            (!mats.is_empty()).then(|| format!("{t} in {}", mats.join(", ")))
        })
        .collect::<Vec<_>>()
        .join("; ")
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
                machine: text(r, "machine"),
                feature: text(r, "feature"),
                tier: text(r, "tier"),
                materials: texts(r, "materials"),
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

    /// The tier of one feature of one post for each material, the worse tier within one
    /// material (`tiers_by_material` in `support/supportlib.py`).
    pub fn tiers_by_material(&self, post: &str, feature: &str) -> BTreeMap<&str, &'static str> {
        let mut out: BTreeMap<&str, usize> = BTreeMap::new();
        for r in &self.rows {
            if r.post != post || r.feature != feature || r.older {
                continue;
            }
            let Some(i) = TIER_ORDER.iter().position(|t| *t == r.tier) else {
                continue;
            };
            for m in &r.materials {
                let worst = out.entry(m).or_insert(i);
                *worst = i.min(*worst);
            }
        }
        out.into_iter().map(|(m, i)| (m, TIER_ORDER[i])).collect()
    }

    /// Only the reports that name one of `names` as their machine.
    pub fn on_machine(&self, names: &[String]) -> Support {
        Support {
            rows: self
                .rows
                .iter()
                .filter(|r| names.contains(&r.machine))
                .cloned()
                .collect(),
            ..Support::default()
        }
    }

    /// The current reports (not for an older post file) of one post, of one feature when given.
    pub fn current_reports(&self, post: &str, feature: Option<&str>) -> usize {
        self.rows
            .iter()
            .filter(|r| r.post == post && !r.older && feature.is_none_or(|f| r.feature == f))
            .count()
    }
}

/// `/support`: by machine (`vendor`, `model`) or by post (`post`).
pub fn run(s: &Support, ms: &Machines, help: &Help, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let feature = opt_str(options, "feature");
    if feature.is_some_and(|f| !FEATURES.contains(&f)) {
        return Reply::new("Unknown feature. Pick one from the list.");
    }
    let (vendor, model) = (opt_str(options, "vendor"), opt_str(options, "model"));
    if opt_str(options, "post").is_some() && (model.is_some() || vendor.is_some()) {
        return Reply::new("Give a post or a machine (vendor and model), not both.");
    }
    if let Some(model) = model {
        return cmd_machine::run(ms, s, help, vendor, model, feature, public);
    }
    let Some(post) = opt_str(options, "post") else {
        return Reply::new(match vendor {
            Some(v) => format!("Pick a model of `{v}` from the list that appears while you type."),
            None => "Pick a machine (`/support vendor:Tormach model:Tormach 770MX`) or a post \
                     (`/support post:Haas`)."
                .to_string(),
        });
    };
    let Some(post) = s.posts.iter().find(|p| p.eq_ignore_ascii_case(post)) else {
        return Reply::new(format!(
            "No post named `{post}`. Pick one from the list that appears while you type."
        ));
    };
    let features: Vec<&str> = match feature {
        Some(f) => FEATURES.iter().copied().filter(|x| *x == f).collect(),
        None => FEATURES.to_vec(),
    };
    let mut text = format!("**{post}** post, support tier by feature\n");
    let mut pending = 0;
    for f in &features {
        let (tier, n) = s.tier(post, f);
        if tier == "Pending" && n == 0 && features.len() > 1 {
            pending += 1;
        } else {
            let mats = materials_text(&s.tiers_by_material(post, f));
            let behind = if mats.is_empty() {
                String::new()
            } else {
                format!("; by material: {mats}")
            };
            text.push_str(&format!("- {f}: {tier} ({n} current report(s)){behind}\n"));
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
    text.push_str(&help.support_lines(post));
    Reply::new(text).ending(tier_end()).visible(public)
}

/// The closing lines of both views of `/support`.
pub fn tier_end() -> String {
    format!(
        "A tier is not a safety certificate: it says what people reported for one feature of one post.\n{ADVICE}"
    )
}
