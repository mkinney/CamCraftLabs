//! `/formula <name> ...`: scallop height and stepover, chip thinning, spindle speed and
//! table feed, from the `formulas` crate (CamCraftLabs#20), with the source of each formula
//! from `data/formulas/formulas.jsonl` and `data/refs/refs.jsonl`. Our own code.

use std::collections::HashMap;
use std::path::Path;

use formulas::{
    engagement_angle, mean_chip_thickness, scallop_height, scallop_stepover, spindle_speed,
    table_feed,
};
use serde_json::Value;

use crate::reply::{ADVICE, Reply, opt_bool, opt_f64, subcommand};

/// Relation and source text of each formula id.
#[derive(Default)]
pub struct Sources(HashMap<String, (String, String)>);

fn lines(path: &Path) -> Result<Vec<Value>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{}: {e}", path.display())))
        .collect()
}

impl Sources {
    pub fn load(root: &Path) -> Result<Self, String> {
        let refs: HashMap<String, String> = lines(&root.join("data/refs/refs.jsonl"))?
            .iter()
            .filter_map(|r| {
                Some((
                    r["id"].as_str()?.to_string(),
                    r["title"].as_str()?.to_string(),
                ))
            })
            .collect();
        let mut map = HashMap::new();
        for f in lines(&root.join("data/formulas/formulas.jsonl"))? {
            let (Some(id), Some(rel)) = (f["id"].as_str(), f["relation"].as_str()) else {
                continue;
            };
            let s = &f["source"];
            let what = s["ref"]
                .as_str()
                .and_then(|r| refs.get(r).cloned())
                .or_else(|| s["citation"].as_str().map(str::to_string))
                .unwrap_or_else(|| "(no source recorded)".into());
            let page = s["pdf_page"].as_str().unwrap_or("?");
            map.insert(
                id.to_string(),
                (rel.to_string(), format!("{what}, PDF page {page}")),
            );
        }
        Ok(Self(map))
    }

    fn line(&self, id: &str) -> String {
        match self.0.get(id) {
            Some((rel, src)) => format!("Formula: `{rel}`\nSource: {src}\n"),
            None => String::new(),
        }
    }
}

fn need(o: &[Value], names: &[&str]) -> Result<Vec<f64>, String> {
    names
        .iter()
        .map(|n| opt_f64(o, n).ok_or_else(|| format!("`{n}` is missing")))
        .collect()
}

fn num(v: f64) -> String {
    format!("{v:.4}")
}

fn answer(src: &Sources, sub: &str, o: &[Value]) -> Result<String, String> {
    match sub {
        "scallop-height" => {
            let v = need(o, &["radius", "stepover"])?;
            let h = scallop_height(v[0], v[1]).map_err(|e| e.to_string())?;
            Ok(format!(
                "Cusp height between ball-end passes: **{} mm** (ball radius {} mm, stepover {} mm).\n{}",
                num(h),
                v[0],
                v[1],
                src.line("scallop-ball-flat")
            ))
        }
        "scallop-stepover" => {
            let v = need(o, &["radius", "cusp"])?;
            let s = scallop_stepover(v[0], v[1]).map_err(|e| e.to_string())?;
            Ok(format!(
                "Stepover that leaves a {} mm cusp: **{} mm** (ball radius {} mm).\n{}",
                v[1],
                num(s),
                v[0],
                src.line("scallop-ball-flat")
            ))
        }
        "chip-thinning" => {
            let v = need(o, &["feed_per_tooth", "radial_width", "diameter"])?;
            let phi = engagement_angle(v[1], v[2]).map_err(|e| e.to_string())?;
            let hm = mean_chip_thickness(v[0], phi).map_err(|e| e.to_string())?;
            Ok(format!(
                "Engagement angle {} deg; mean chip thickness **{} mm** against {} mm feed per tooth (ratio {}).\n{}{}",
                num(phi.to_degrees()),
                num(hm),
                v[0],
                num(hm / v[0]),
                src.line("engagement-angle"),
                src.line("mean-chip-thickness")
            ))
        }
        "rpm" => {
            let v = need(o, &["surface_speed", "diameter"])?;
            let n = spindle_speed(v[0], v[1]).map_err(|e| e.to_string())?;
            Ok(format!(
                "Spindle speed: **{} rev/min** (cutting speed {} m/min, diameter {} mm).\n{}",
                num(n),
                v[0],
                v[1],
                src.line("spindle-speed-feed")
            ))
        }
        "feed" => {
            let v = need(o, &["feed_per_tooth", "teeth", "rpm"])?;
            if v[1].fract() != 0.0 || !(1.0..=1000.0).contains(&v[1]) {
                return Err("`teeth` must be a whole number from 1 to 1000".into());
            }
            let f = table_feed(v[0], v[1] as u32, v[2]).map_err(|e| e.to_string())?;
            Ok(format!(
                "Table feed: **{} mm/min** ({} mm per tooth, {} teeth, {} rev/min).\n{}",
                num(f),
                v[0],
                v[1],
                v[2],
                src.line("spindle-speed-feed")
            ))
        }
        other => Err(format!("unknown formula `{other}`")),
    }
}

pub fn run(src: &Sources, options: &[Value]) -> Reply {
    let Some((sub, inner)) = subcommand(options) else {
        return Reply::new(
            "Pick a formula: scallop-height, scallop-stepover, chip-thinning, rpm or feed.",
        );
    };
    let public = opt_bool(inner, "post_to_channel");
    match answer(src, sub, inner) {
        Ok(t) => Reply::new(format!("{t}{ADVICE}")).visible(public),
        Err(e) => Reply::new(format!("Cannot work that out: {e}.")).visible(false),
    }
}
