//! Machine file: travels, limits and tool changer of one machine, each with its
//! source. Provenance: our own TOML format; the values come from the file itself.

use serde::Deserialize;

/// One machine, as a TOML file (see `machines/tormach-770mx.toml`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    pub name: String,
    /// The control's ncfacts name (`data/ncfacts/<control>.jsonl`).
    pub control: String,
    /// `mill`, `lathe`, ...: selects the facts that apply.
    pub kind: String,
    /// Unit of every length in this file: `inch` or `mm`.
    pub units: String,
    /// Where the values come from, and how sure they are.
    pub source: String,
    pub travel: Travel,
    pub spindle: Spindle,
    pub feed: Feed,
    pub changer: Changer,
    pub cycles: Cycles,
}

/// Values of the canned cycles that the manual facts do not give.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cycles {
    /// Rise (G73) or re-entry gap (G83) between pecks, in `units`.
    pub peck_clearance: f64,
}

/// Length of travel of each linear axis (not the position range: the work
/// offsets are not known, so only the span of a program is checked).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spindle {
    pub min_rpm: f64,
    pub max_rpm: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feed {
    /// Highest cutting feed, in `units` per minute.
    pub max_per_min: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changer {
    pub pockets: i64,
}

impl Machine {
    /// Reads a machine file.
    pub fn from_toml(text: &str) -> Result<Machine, String> {
        let m: Machine = toml::from_str(text).map_err(|e| format!("machine file: {e}"))?;
        if m.units != "inch" && m.units != "mm" {
            return Err(format!(
                "machine file: units must be `inch` or `mm`, not `{}`",
                m.units
            ));
        }
        if m.source.trim().is_empty() {
            return Err("machine file: `source` is empty".to_string());
        }
        Ok(m)
    }

    /// Factor from the machine's unit to program units (`inch_program` is G20).
    pub fn to_program(&self, inch_program: bool) -> f64 {
        match (self.units.as_str(), inch_program) {
            ("inch", false) => 25.4,
            ("mm", true) => 1.0 / 25.4,
            _ => 1.0,
        }
    }
}
