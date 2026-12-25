//! The short list behind the Make it page (CamCraftLabs#1295): data/machinability/worksheet.json,
//! with the starting values, the bar sizes and the finish of each material, and its check.
//! Provenance: our own form; each number in the file names its public source and the page.

use crate::data_texts;
use crate::text::tr;
use serde::Deserialize;
use std::collections::BTreeMap;

const TABLE: &str = include_str!("../../../../data/machinability/worksheet.json");

/// The end mill row of a material: carbide, uncoated.
#[derive(Debug, Clone, Deserialize)]
pub struct Mill {
    /// Surface speed, ft/min: the low end of the source's range.
    pub sfm: f64,
    /// The flutes that the feed is worked out for.
    pub flutes: f64,
    /// Feed in inches per tooth, for each size of `Table::end_mills_in`: the low end.
    pub ipt: Vec<f64>,
    /// The deepest layer in a slot, in tool diameters, when a source gives it.
    pub slot_depth: Option<f64>,
    pub source: String,
    #[serde(default)]
    pub slot_source: Option<String>,
}

/// One bar thickness and the widths it is sold in, in inches.
#[derive(Debug, Clone, Deserialize)]
pub struct Bar {
    pub thick: f64,
    pub wide: Vec<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Bars {
    pub source: String,
    pub sizes: Vec<Bar>,
}

/// One material of the short list.
#[derive(Debug, Clone, Deserialize)]
pub struct Row {
    pub reason: String,
    pub reason_source: String,
    pub mill: Mill,
    /// Surface speed of a high speed steel drill, ft/min.
    pub drill_sfm: f64,
    pub drill_source: String,
    pub bars: Option<Bars>,
    /// Not to be cut without coolant that runs.
    #[serde(default)]
    pub coolant_only: bool,
    /// What to watch in the cut, when there is something.
    #[serde(default)]
    pub care: Option<String>,
    pub finish: String,
    pub finish_effect: String,
    pub finish_source: Option<String>,
}

/// The feed of a drill up to this size, inches per turn.
#[derive(Debug, Clone, Deserialize)]
pub struct DrillFeed {
    pub up_to_in: f64,
    pub ipr: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub materials: BTreeMap<String, Row>,
    /// The end mills that the page picks from, smallest first.
    pub end_mills_in: Vec<f64>,
    pub drill_feed: Vec<DrillFeed>,
    /// The share of the table speed that a first run starts with.
    pub start_share: f64,
    pub start_source: String,
}

/// The table, with its texts in the user's language.
pub fn table() -> Result<Table, String> {
    let t: Table = data_texts::parse(&data_texts::WORKSHEET, "", TABLE)
        .map_err(|e| tr!("worksheet.table", error = e))?;
    let rows = t.materials.values();
    let mut sizes = rows.map(|r| r.mill.ipt.len());
    if sizes.any(|n| n != t.end_mills_in.len()) {
        return Err(tr!("worksheet.table", error = "ipt"));
    }
    Ok(t)
}

/// An inch size as a shop says it: `1/4`, `2`, `1-3/4`, to 1/64 inch.
pub fn inch(x: f64) -> String {
    let all = (x * 64.0).round().max(0.0) as u64;
    let (whole, mut top, mut bottom) = (all / 64, all % 64, 64);
    while top > 0 && top % 2 == 0 {
        (top, bottom) = (top / 2, bottom / 2);
    }
    match (whole, top) {
        (w, 0) => w.to_string(),
        (0, t) => format!("{t}/{bottom}"),
        (w, t) => format!("{w}-{t}/{bottom}"),
    }
}

#[cfg(test)]
mod tests {
    use super::inch;

    #[test]
    fn inch_sizes_read_as_a_shop_says_them() {
        let all = [0.25, 0.375, 1.0, 1.75, 1.625].map(inch);
        assert_eq!(all, ["1/4", "3/8", "1", "1-3/4", "1-5/8"]);
    }
}
