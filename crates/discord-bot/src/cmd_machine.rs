//! `/support vendor:<vendor> model:<model>`: the machine view of CamCraftLabs#44's `/support`
//! row. It reads the machine list `data/support/machines.toml` (from CamCraft's machine files)
//! and the capability-to-feature map `data/support/capabilities.toml` (CamCraftLabs#40), and
//! shows the machine's type and post, each capability with the tier of its feature, what the
//! file cannot show, the post's stage and the open help asks. A tier counts only for the machine
//! that the report names, not for the other machines of its post (owner decision 2026-12-07,
//! `docs/decisions/88-support-page.md`), as in `machine_row` of `support/page_status.py`.
//! Our own code.

use std::path::Path;

use serde_json::Value;

use crate::cmd_help::{ASK_TYPES, Help};
use crate::cmd_support::{Support, materials_text};
use crate::reply::{ADVICE, Reply};

/// One machine of `machines.toml`, with what the `/support` machine view shows.
#[derive(Debug, Clone)]
pub struct Machine {
    pub vendor: String,
    pub model: String,
    pub kind: String,
    /// The CamCraft post of the machine file; empty when the file names none.
    pub post: String,
    pub capabilities: Vec<String>,
    pub unconfirmed: Vec<String>,
}

/// The vendor of a machine file that is for no maker (`GENERIC` in `support/statuslib.py`).
const GENERIC: &str = "Generic";

impl Machine {
    /// The names a report can have for this machine: the model, and the name that the intake
    /// writes (`machine_name` in `support/statuslib.py`).
    pub fn report_names(&self) -> [String; 2] {
        let (vendor, model) = (&self.vendor, &self.model);
        let starts = model.to_lowercase().starts_with(&vendor.to_lowercase());
        let full = if vendor == GENERIC || starts {
            model.clone()
        } else {
            format!("{vendor} {model}")
        };
        [model.clone(), full]
    }
}

#[derive(Default)]
pub struct Machines {
    pub list: Vec<Machine>,
    /// Capability name and its support feature (`None`: "no test yet").
    pub features: Vec<(String, Option<String>)>,
}

fn table(path: &Path) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse().map_err(|e| format!("{}: {e}", path.display()))
}

fn rows(t: &toml::Table, key: &str) -> Vec<toml::Value> {
    t.get(key)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

fn text(v: &toml::Value, key: &str) -> Option<String> {
    v.get(key).and_then(toml::Value::as_str).map(str::to_string)
}

pub(crate) fn texts(v: &toml::Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

impl Machines {
    pub fn load(root: &Path) -> Result<Self, String> {
        let dir = root.join("data/support");
        let list = rows(&table(&dir.join("machines.toml"))?, "machine")
            .iter()
            .map(|m| {
                Ok(Machine {
                    vendor: text(m, "vendor").ok_or("machines.toml: a row lacks `vendor`")?,
                    model: text(m, "model").ok_or("machines.toml: a row lacks `model`")?,
                    kind: text(m, "type").unwrap_or_default(),
                    post: text(m, "post").unwrap_or_default(),
                    capabilities: texts(m, "capabilities"),
                    unconfirmed: texts(m, "unconfirmed"),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        if list.is_empty() {
            return Err("machines.toml has no [[machine]]".to_string());
        }
        let features = rows(&table(&dir.join("capabilities.toml"))?, "capability")
            .iter()
            .filter_map(|c| Some((text(c, "name")?, text(c, "feature"))))
            .collect();
        Ok(Self { list, features })
    }

    /// The vendors, each once, in list order.
    pub fn vendors(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for m in &self.list {
            if !v.contains(&m.vendor) {
                v.push(m.vendor.clone());
            }
        }
        v
    }

    /// The models, of one vendor when a known vendor is given.
    pub fn models(&self, vendor: Option<&str>) -> Vec<String> {
        let known = vendor.filter(|v| self.list.iter().any(|m| m.vendor.eq_ignore_ascii_case(v)));
        self.list
            .iter()
            .filter(|m| known.is_none_or(|v| m.vendor.eq_ignore_ascii_case(v)))
            .map(|m| m.model.clone())
            .collect()
    }

    /// A machine by its model (also `vendor model` and the form's `vendor | model`), of the
    /// given vendor when one is given.
    pub fn find(&self, vendor: Option<&str>, model: &str) -> Option<&Machine> {
        let want = model.trim();
        self.list.iter().find(|m| {
            vendor.is_none_or(|v| m.vendor.eq_ignore_ascii_case(v.trim()))
                && (m.model.eq_ignore_ascii_case(want)
                    || format!("{} {}", m.vendor, m.model).eq_ignore_ascii_case(want)
                    || format!("{} | {}", m.vendor, m.model).eq_ignore_ascii_case(want))
        })
    }

    /// The feature of a capability: `Listed(None)` is "no test yet"; `Unlisted` means
    /// `capabilities.toml` does not name the capability at all.
    fn feature_of(&self, capability: &str) -> Feature<'_> {
        match self.features.iter().find(|(n, _)| n == capability) {
            Some((_, f)) => Feature::Listed(f.as_deref()),
            None => Feature::Unlisted,
        }
    }
}

enum Feature<'a> {
    Listed(Option<&'a str>),
    Unlisted,
}

impl Feature<'_> {
    fn name(&self) -> Option<&str> {
        match self {
            Feature::Listed(f) => *f,
            Feature::Unlisted => None,
        }
    }
}

/// One capability line. `own` holds only the reports on this machine, so a machine with no
/// report of its own is Pending. The line names the post that was reported.
fn capability_line(own: &Support, post: &str, c: &str, f: &Feature<'_>) -> String {
    match f {
        Feature::Listed(Some(f)) if !post.is_empty() => {
            let (_, n) = own.tier(post, f);
            let mats = materials_text(&own.tiers_by_material(post, f));
            let tier = if mats.is_empty() { "Pending" } else { &mats };
            format!("- {c}: {f} {tier} (post {post}: {n} current report(s) on this machine)\n")
        }
        Feature::Listed(Some(f)) => format!("- {c}: {f}\n"),
        Feature::Listed(None) => format!("- {c}: no test yet\n"),
        Feature::Unlisted => format!("- {c}: not in the capability list, so no tier\n"),
    }
}

/// The open help asks that name this machine, counted by type.
fn machine_asks(help: &Help, model: &str) -> String {
    let asks: Vec<_> = help
        .asks
        .iter()
        .filter(|a| {
            a.machine
                .as_deref()
                .is_some_and(|m| m.eq_ignore_ascii_case(model))
        })
        .collect();
    if asks.is_empty() {
        return "Open help asks for this machine: none.\n".to_string();
    }
    let kinds: Vec<String> = ASK_TYPES
        .iter()
        .filter_map(|k| {
            let n = asks.iter().filter(|a| a.kind == *k).count();
            (n > 0).then(|| format!("{k} {n}"))
        })
        .collect();
    format!(
        "Open help asks for this machine: {} ({}).\n",
        asks.len(),
        kinds.join(", ")
    )
}

/// The machine view. `feature`, when given, keeps only the capabilities of that feature.
pub fn run(
    ms: &Machines,
    s: &Support,
    help: &Help,
    vendor: Option<&str>,
    model: &str,
    feature: Option<&str>,
    public: bool,
) -> Reply {
    if let Some(v) = vendor
        && !ms
            .list
            .iter()
            .any(|m| m.vendor.eq_ignore_ascii_case(v.trim()))
    {
        return Reply::new(format!(
            "No vendor named `{v}`. Pick one from the list that appears while you type."
        ));
    }
    let Some(m) = ms.find(vendor, model) else {
        return Reply::new(format!(
            "No machine named `{model}`. Pick one from the list that appears while you type."
        ));
    };
    let mut out = format!("**{}** ({}, {})\n", m.model, m.vendor, m.kind);
    if m.post.is_empty() {
        out.push_str("CamCraft post: none named by the machine file, so no tier.\n");
    } else {
        out.push_str(&format!("CamCraft post: {}\n", m.post));
    }
    out.push_str("Capabilities (from the machine file):\n");
    let own = s.on_machine(&m.report_names());
    let mut shown = 0;
    for c in &m.capabilities {
        let f = ms.feature_of(c);
        if feature.is_some_and(|want| f.name() != Some(want)) {
            continue;
        }
        shown += 1;
        out.push_str(&capability_line(&own, &m.post, c, &f));
    }
    if shown == 0 {
        out.push_str("- none for this feature\n");
    }
    let others = s.current_reports(&m.post) - own.current_reports(&m.post);
    if others > 0 {
        out.push_str(&format!(
            "{others} other report(s) on this post do not name this machine, so they give it no tier: `/support post:{}`.\n",
            m.post
        ));
    }
    if !m.unconfirmed.is_empty() {
        out.push_str(&format!(
            "Not shown by the file (a reporter confirms): {}.\n",
            m.unconfirmed.join(", ")
        ));
    }
    out.push_str(&machine_asks(help, &m.model));
    if !m.post.is_empty() {
        out.push_str(&help.support_lines(&m.post));
    }
    out.push_str("A tier is not a safety certificate: it says what people reported for one feature of one post.\n");
    out.push_str(ADVICE);
    Reply::new(out).visible(public)
}

/// The autocomplete pool of `/support`'s `vendor` and `model` options.
pub fn autocomplete(ms: &Machines, focused: &str, options: &[Value]) -> Vec<String> {
    match focused {
        "vendor" => ms.vendors(),
        "model" => ms.models(crate::reply::opt_str(options, "vendor")),
        _ => Vec::new(),
    }
}
