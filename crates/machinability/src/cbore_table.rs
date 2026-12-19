//! The socket head cap screw table of MACH-CBORE (CamCraftLabs#640): clearance drills,
//! counterbore diameter and head height of each screw, in mm.
//! Provenance: Machinery's Handbook 31st ed., p. 1744 and p. 1815
//! (data/machinability/counterbores.json, numbers only); the tolerances are our own.

use serde::Deserialize;

const COUNTERBORES_JSON: &str = include_str!("../../../data/machinability/counterbores.json");
const MM_PER_INCH: f64 = 25.4;

#[derive(Debug, Deserialize)]
struct Data {
    tolerance_mm: f64,
    clearance_slack_mm: f64,
    tables: Vec<Table>,
}

#[derive(Debug, Deserialize)]
struct Table {
    series: String,
    unit: String,
    page: String,
    /// True when every row was compared with the page; a row may say so on its own.
    checked: bool,
    screws: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    screw: String,
    close: f64,
    normal: f64,
    cbore: f64,
    head: f64,
    #[serde(default)]
    checked: Option<bool>,
}

/// One cap screw of the table, its sizes in mm.
#[derive(Debug, Clone, PartialEq)]
pub struct Screw {
    /// As a finding names it: `M6`, `#10` or `1/4-inch`.
    pub name: String,
    pub close: f64,
    pub normal: f64,
    pub cbore: f64,
    pub head: f64,
    /// The handbook page of the row.
    pub page: String,
    /// False while the row is not yet compared with the page.
    pub checked: bool,
}

/// The screw table and its tolerances.
#[derive(Debug, Clone)]
pub struct Screws {
    /// How far the counterbore may be from the table size, mm (our own tolerance).
    pub tolerance: f64,
    /// How far the clearance hole may be outside the close-fit to normal-fit range, mm.
    pub slack: f64,
    pub screws: Vec<Screw>,
}

impl Screws {
    /// The screws whose clearance hole is a hole of diameter `hole` (mm).
    pub fn for_hole(&self, hole: f64) -> Vec<&Screw> {
        let eps = 1e-6;
        self.screws
            .iter()
            .filter(|w| hole >= w.close - self.slack - eps && hole <= w.normal + self.slack + eps)
            .collect()
    }

    /// True when `dia` (mm) is the counterbore diameter of screw `w`, within the tolerance.
    pub fn fits(&self, w: &Screw, dia: f64) -> bool {
        (dia - w.cbore).abs() <= self.tolerance + 1e-6
    }
}

/// The screws of counterbores.json, both tables, in mm.
pub fn screws() -> Result<Screws, String> {
    let d: Data = serde_json::from_str(COUNTERBORES_JSON)
        .map_err(|e| format!("machinability counterbores.json: {e}"))?;
    let mut screws = Vec::new();
    for t in &d.tables {
        let k = match t.unit.as_str() {
            "mm" => 1.0,
            "in" => MM_PER_INCH,
            u => {
                return Err(format!(
                    "machinability counterbores.json: {}: unknown unit {u}",
                    t.series
                ));
            }
        };
        for r in &t.screws {
            let name = match (k == 1.0, r.screw.starts_with('#')) {
                (true, _) | (false, true) => r.screw.clone(),
                (false, false) => format!("{}-inch", r.screw),
            };
            screws.push(Screw {
                name,
                close: r.close * k,
                normal: r.normal * k,
                cbore: r.cbore * k,
                head: r.head * k,
                page: t.page.clone(),
                checked: r.checked.unwrap_or(t.checked),
            });
        }
    }
    Ok(Screws {
        tolerance: d.tolerance_mm,
        slack: d.clearance_slack_mm,
        screws,
    })
}
