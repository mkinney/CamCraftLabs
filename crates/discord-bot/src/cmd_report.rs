//! `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]`: the four-number
//! support test report of the LABS-TP1 part (CamCraftLabs#105). The grade comes only from
//! the tolerance bands of `data/support/testpart.toml`; the answer carries the proposed
//! tier, the four numbers with their bands, and the pre-filled report link. The two fields
//! a person must do (the NC software version, the tick box) stay open, and the row still
//! goes through `support/intake.py` in a pull request a person accepts (the bot holds no
//! GitHub token, by the design of CamCraftLabs#44).
//!
//! The grade and the link are written twice (`support/reportlib.py` and here); the drift
//! test in `drift_tests.rs` runs the Python one and demands the same answer. Provenance:
//! our own code; the link parameters are the fields of the report form (NeoTech/Camcraft#5162).

use std::path::Path;

use serde_json::Value;

use crate::cmd_help::form_link;
use crate::reply::{ADVICE, Reply, opt_bool, opt_f64, opt_str};

/// The four measurements, in the order the part, the sheet and the report state them
/// (the same order as `ORDER` in `support/reportlib.py`).
pub const ORDER: [&str; 4] = ["length_x", "width_y", "bore_diameter", "bore_depth"];
/// The evidence of a report of a cut part (`support/supportlib.py` `EVIDENCE`).
pub const EVIDENCE: &str = "measured-part";

/// One measurement and its tolerance band, in both units (`data/support/testpart.toml`).
#[derive(Debug, Clone)]
pub struct Measurement {
    pub id: String,
    pub label: String,
    pub nominal_inch: f64,
    pub nominal_mm: f64,
    pub band_inch: f64,
    pub band_mm: f64,
}

/// A machine of `data/support/machines.toml`, reduced to what a report needs.
#[derive(Debug, Clone)]
pub struct Machine {
    pub vendor: String,
    pub model: String,
    pub post: String,
}

/// One graded measurement: the value against its nominal and band.
#[derive(Debug, Clone)]
pub struct Graded {
    pub label: String,
    pub value: f64,
    pub nominal: f64,
    pub band: f64,
    pub deviation: f64,
    pub in_band: bool,
}

/// The grade of the four numbers: the unit, the four results, the ones out of band, the tier.
#[derive(Debug)]
pub struct Grade {
    pub units: String,
    pub results: Vec<Graded>,
    pub out: Vec<String>,
    pub tier: String,
}

#[derive(Default)]
pub struct Report {
    pub part: String,
    pub feature: String,
    pub material: String,
    pub commit: String,
    pub tier_all_in: String,
    pub tier_any_out: String,
    pub rule: String,
    pub measures: Vec<Measurement>,
    /// Post name and its pinned file hash (`data/support/posts.toml`).
    pub posts: Vec<(String, String)>,
    pub machines: Vec<Machine>,
}

fn load(path: &Path) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse().map_err(|e| format!("{}: {e}", path.display()))
}

fn s(v: &toml::Value, key: &str) -> Result<String, String> {
    v.get(key)
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("a row lacks `{key}`"))
}

fn ts(t: &toml::Table, key: &str) -> Result<String, String> {
    t.get(key)
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("the file lacks `{key}`"))
}

fn f(v: &toml::Value, key: &str) -> Result<f64, String> {
    v.get(key)
        .and_then(toml::Value::as_float)
        .ok_or_else(|| format!("a row lacks the number `{key}`"))
}

impl Report {
    /// Loads the report data of a checkout of this repository (`data/support/`).
    pub fn load(root: &Path) -> Result<Self, String> {
        let dir = root.join("data/support");
        let tp = load(&dir.join("testpart.toml"))?;
        let rows = tp
            .get("measurement")
            .and_then(toml::Value::as_array)
            .ok_or("testpart.toml has no [[measurement]]")?;
        let measures: Vec<Measurement> = rows
            .iter()
            .map(|m| {
                Ok(Measurement {
                    id: s(m, "id")?,
                    label: s(m, "label")?,
                    nominal_inch: f(m, "nominal_inch")?,
                    nominal_mm: f(m, "nominal_mm")?,
                    band_inch: f(m, "band_inch")?,
                    band_mm: f(m, "band_mm")?,
                })
            })
            .collect::<Result<_, String>>()?;
        let ids: Vec<&str> = measures.iter().map(|m| m.id.as_str()).collect();
        if ids != ORDER {
            return Err(format!(
                "testpart.toml measures {ids:?}, expected {ORDER:?}"
            ));
        }
        let tier = tp.get("tier").ok_or("testpart.toml has no [tier]")?;
        let posts = load(&dir.join("posts.toml"))?;
        let post_rows = posts
            .get("post")
            .and_then(toml::Value::as_array)
            .ok_or("posts.toml has no [[post]]")?;
        let pins: Vec<(String, String)> = post_rows
            .iter()
            .map(|p| Ok((s(p, "name")?, s(p, "sha256")?)))
            .collect::<Result<_, String>>()?;
        let machines = load(&dir.join("machines.toml"))?;
        let machine_rows = machines
            .get("machine")
            .and_then(toml::Value::as_array)
            .ok_or("machines.toml has no [[machine]]")?;
        let machines: Vec<Machine> = machine_rows
            .iter()
            .map(|m| {
                Ok(Machine {
                    vendor: s(m, "vendor")?,
                    model: s(m, "model")?,
                    post: m
                        .get("post")
                        .and_then(toml::Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            part: ts(&tp, "part")?,
            feature: ts(&tp, "feature")?,
            material: ts(&tp, "material")?,
            commit: ts(&posts, "camcraft_commit")?,
            tier_all_in: s(tier, "all_in_band")?,
            tier_any_out: s(tier, "any_out_of_band")?,
            rule: s(tier, "rule")?,
            measures,
            posts: pins,
            machines,
        })
    }

    /// The machine names the autocomplete offers (the model names, in list order).
    pub fn machine_options(&self) -> Vec<String> {
        self.machines.iter().map(|m| m.model.clone()).collect()
    }

    /// A machine by its model name, `vendor model` or the form's `vendor | model`
    /// (the same spellings as `find_machine` in `support/reportlib.py`).
    pub fn find_machine(&self, text: &str) -> Option<&Machine> {
        let want = text.trim().to_ascii_lowercase();
        self.machines.iter().find(|m| {
            m.model.eq_ignore_ascii_case(&want)
                || format!("{} {}", m.vendor, m.model).eq_ignore_ascii_case(&want)
                || format!("{} | {}", m.vendor, m.model).eq_ignore_ascii_case(&want)
        })
    }

    /// A shipped post by name (the same match as `find_post` in `support/reportlib.py`).
    pub fn find_post(&self, text: &str) -> Option<&(String, String)> {
        self.posts
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(text.trim()))
    }

    /// The unit of the four numbers: the one given when there is one, else the one each
    /// number is nearest its nominal in (a tie reads inch, as in `support/reportlib.py`).
    /// A number nearer the other unit's nominal makes the four disagree: refused.
    pub fn units(&self, values: &[f64], given: Option<&str>) -> Result<String, String> {
        if let Some(u) = given {
            return match u {
                "inch" | "mm" => Ok(u.to_string()),
                _ => Err("the unit must be inch or mm".to_string()),
            };
        }
        let mut units: Vec<&str> = Vec::new();
        for (m, v) in self.measures.iter().zip(values) {
            let (d_inch, d_mm) = ((v - m.nominal_inch).abs(), (v - m.nominal_mm).abs());
            let u = if d_inch <= d_mm { "inch" } else { "mm" };
            if !units.contains(&u) {
                units.push(u);
            }
        }
        match units.len() {
            1 => Ok(units[0].to_string()),
            _ => Err(
                "the four numbers do not agree on a unit; run the command again with units set \
                 to inch or mm"
                    .to_string(),
            ),
        }
    }

    /// The grade of the four numbers against the bands (the same rule as `grade_all` in
    /// `support/reportlib.py`: in band when the deviation is within the band).
    pub fn grade(&self, values: &[f64], units: &str) -> Grade {
        let inch = units == "inch";
        let mut results = Vec::new();
        let mut out = Vec::new();
        for (m, v) in self.measures.iter().zip(values) {
            let nominal = if inch { m.nominal_inch } else { m.nominal_mm };
            let band = if inch { m.band_inch } else { m.band_mm };
            let deviation = v - nominal;
            let in_band = deviation.abs() <= band + 1e-9;
            if !in_band {
                out.push(m.id.clone());
            }
            results.push(Graded {
                label: m.label.clone(),
                value: *v,
                nominal,
                band,
                deviation,
                in_band,
            });
        }
        let tier = if out.is_empty() {
            self.tier_all_in.clone()
        } else {
            self.tier_any_out.clone()
        };
        Grade {
            units: units.to_string(),
            results,
            out,
            tier,
        }
    }

    /// The Notes field of the report: the part, the four numbers, the bands, the proposal
    /// (the same text as `notes_text` in `support/reportlib.py`).
    pub fn notes_text(&self, post: &str, machine: &str, g: &Grade, user_notes: &str) -> String {
        let mut lines = vec![
            format!(
                "{} support test part, {} program, post {} on {}.",
                self.part, g.units, post, machine
            ),
            "Measured with calipers:".to_string(),
        ];
        for r in &g.results {
            let state = if r.in_band {
                "in band".to_string()
            } else {
                format!("OUT of band by {}", num(r.deviation.abs()))
            };
            lines.push(format!(
                "- {} {} (nominal {}, band +/-{}): {state}",
                r.label,
                num(r.value),
                fixed3(r.nominal),
                fixed3(r.band)
            ));
        }
        lines.push(format!("The bands propose {}: {}", g.tier, self.rule));
        let notes = user_notes.split_whitespace().collect::<Vec<_>>().join(" ");
        if !notes.is_empty() {
            lines.push(format!("Reporter's notes: {notes}"));
        }
        lines.join("\n")
    }

    /// The query parameters of the pre-filled report link, in form order (the same fields
    /// as `link_params` in `support/reportlib.py`); empty values are left out.
    pub fn link_params(
        &self,
        post: &Machine,
        post_name: &str,
        sha: &str,
        g: &Grade,
        tester: &str,
        notes: &str,
    ) -> Vec<(&str, String)> {
        let release: String = self.commit.chars().take(12).collect();
        let mut params: Vec<(&str, String)> = vec![
            ("post", post_name.to_string()),
            ("vendor", post.vendor.clone()),
            ("model", format!("{} | {}", post.vendor, post.model)),
            (
                "machine_type",
                "As in CamCraft's machine file (known machines)".to_string(),
            ),
            ("control", post.post.clone()),
            ("feature", self.feature.clone()),
            ("tier", g.tier.clone()),
            ("evidence", EVIDENCE.to_string()),
            ("material", self.material.clone()),
            ("release", release),
            ("post_hash", sha.to_string()),
            ("tester", tester.to_string()),
            ("notes", notes.to_string()),
        ];
        params.retain(|(_, v)| !v.is_empty());
        params
    }
}

/// A measured value or a deviation: up to 4 decimals, no trailing zeros
/// (the same as `_num` in `support/reportlib.py`).
pub fn num(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0');
    let s = s.trim_end_matches('.');
    if s.is_empty() {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A nominal or a band: three decimals (the same as `_fixed3` in `support/reportlib.py`).
pub fn fixed3(v: f64) -> String {
    format!("{v:.3}")
}

/// `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]`.
pub fn run(r: &Report, repo: &str, tester: &str, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let (Some(post), Some(machine)) = (opt_str(options, "post"), opt_str(options, "machine"))
    else {
        return Reply::new(
            "Pick the post and the machine from the lists, and give the four measured numbers.",
        )
        .visible(public);
    };
    let Some((post_name, sha)) = r.find_post(post) else {
        return Reply::new(format!(
            "No post named `{post}`. Pick one from the list that appears while you type."
        ))
        .visible(public);
    };
    let Some(machine) = r.find_machine(machine) else {
        return Reply::new(format!(
            "`{machine}` is not a machine on the list. Pick one from the list that appears \
             while you type; for a machine not on the list, file the full form instead."
        ))
        .visible(public);
    };
    let values: Vec<f64> = ["x", "y", "bore", "depth"]
        .iter()
        .filter_map(|name| opt_f64(options, name))
        .collect();
    if values.len() != ORDER.len() {
        return Reply::new(
            "Give the four measured numbers: x (length), y (width), bore (diameter) and depth.",
        )
        .visible(public);
    }
    let units = match r.units(&values, opt_str(options, "units")) {
        Ok(u) => u,
        Err(e) => return Reply::new(e).visible(public),
    };
    let g = r.grade(&values, &units);
    let notes = r.notes_text(
        post_name,
        &machine.model,
        &g,
        opt_str(options, "notes").unwrap_or(""),
    );
    let params = r.link_params(machine, post_name, sha, &g, tester, &notes);
    let fields: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let link = form_link(repo, "support-report.yml", &fields);
    let mut text = format!(
        "**{} support test report**: {post_name} on {}, {units} program.\n",
        r.part, machine.model
    );
    for row in &g.results {
        let state = if row.in_band {
            "in band".to_string()
        } else {
            format!("OUT of band by {}", num(row.deviation.abs()))
        };
        text.push_str(&format!(
            "- {} {} (nominal {}, +/-{}): {state}\n",
            row.label,
            num(row.value),
            fixed3(row.nominal),
            fixed3(row.band)
        ));
    }
    if !g.out.is_empty() {
        text.push_str(&format!("Out of band: {}.\n", g.out.join(", ")));
    }
    text.push_str(&format!("The bands propose {}.\n", g.tier));
    text.push_str(&format!(
        "The report form is filled in, except the NC software version and the box: {link}\n\
         Fill the NC software version, tick the box and submit. A person accepts each report: \
         the accepted row goes into the support record through `support/intake.py` in a pull request.\n\
         A tier is not a safety certificate. Do not write an e-mail address or a phone number in it.\n\
         {ADVICE}"
    ));
    Reply::new(text).visible(public)
}
