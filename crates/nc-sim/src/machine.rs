//! Machine file: travels, limits and tool changer of one machine, each with its
//! source. Provenance: our own TOML format; the values come from the file itself.

use std::collections::BTreeMap;

use serde::Deserialize;

pub use crate::geometry::{Carrier, CollisionTool, Geometry, GeometryFrame, Solid};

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
    /// The first letters of the machine's serial number, `MF` or `ML` (optional):
    /// which operator manual the spindle minimum and the feed limits are taken from
    /// (docs/nc-sim-770mx-manual-values.md). A file that names none keeps the
    /// stricter of the two manuals' values (docs/decisions/174-mf-serial-prefix.md).
    #[serde(default)]
    pub serial_prefix: Option<String>,
    pub travel: Travel,
    pub spindle: Spindle,
    pub feed: Feed,
    pub changer: Changer,
    pub cycles: Cycles,
    /// Values of the motion model (cycle time). Each one has its own basis and source;
    /// a value that is missing makes the cycle time "not simulated".
    #[serde(default)]
    pub motion: Motion,
    /// Simple machine solids for the collision check. A solid that is missing makes
    /// the collision check "not simulated".
    #[serde(default)]
    pub geometry: Geometry,
    /// The tool and holder envelope checked against the machine solids.
    #[serde(default)]
    pub collision: Option<CollisionTool>,
    /// Where each machine value comes from (key: `travel.x`, `feed.z`, ...; see
    /// `SOURCED_VALUES`). A value with no entry has only the file's `source`.
    #[serde(default)]
    pub sources: BTreeMap<String, ValueSource>,
}

/// Where one machine value comes from: a text alone, or a text with its basis and page. A
/// text alone names no page that the program can read, so it is never a manual fact.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "SourceEntry")]
pub struct ValueSource {
    pub source: String,
    pub basis: Basis,
    /// Page of the manual (required when `basis = "manual"`).
    pub page: Option<u32>,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "a source is a text, or { source, basis = \"manual\" or \"calibration\", page }"
)]
enum SourceEntry {
    Text(String),
    Full {
        source: String,
        basis: Basis,
        page: Option<u32>,
    },
}

impl From<SourceEntry> for ValueSource {
    fn from(e: SourceEntry) -> ValueSource {
        let (source, basis, page) = match e {
            SourceEntry::Text(source) => (source, Basis::Calibration, None),
            SourceEntry::Full {
                source,
                basis,
                page,
            } => (source, basis, page),
        };
        ValueSource {
            source,
            basis,
            page,
        }
    }
}

/// Where a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// Printed in a manual: `source` names the document and `page` the page.
    Manual,
    /// Not printed in a manual: measured, read from another file, or fitted to timed runs.
    Calibration,
}

impl Basis {
    pub fn word(self) -> &'static str {
        match self {
            Basis::Manual => "manual",
            Basis::Calibration => "calibration",
        }
    }

    /// A manual value that names no page. Printed pages start at 1, so 0 is no page.
    pub(crate) fn lacks_page(self, page: Option<u32>) -> bool {
        self == Basis::Manual && page.is_none_or(|p| p == 0)
    }
}

/// One value of the motion model with its source.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    pub value: f64,
    pub basis: Basis,
    pub source: String,
    /// Page of the manual (required when `basis = "manual"`).
    pub page: Option<u32>,
}

/// One value per linear axis; a missing axis is not known.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AxisParams {
    pub x: Option<Param>,
    pub y: Option<Param>,
    pub z: Option<Param>,
}

impl AxisParams {
    /// The value of axis 0 (X), 1 (Y) or 2 (Z).
    pub fn get(&self, axis: usize) -> Option<&Param> {
        match axis {
            0 => self.x.as_ref(),
            1 => self.y.as_ref(),
            2 => self.z.as_ref(),
            _ => None,
        }
    }
}

/// The motion model's values (see `docs/decisions/121-nc-sim-motion.md`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    /// Rapid (G0) rate of each axis, in `units` per minute.
    #[serde(default)]
    pub rapid: AxisParams,
    /// Acceleration of each axis, in `units` per second squared.
    #[serde(default)]
    pub accel: AxisParams,
    /// Seconds from M6 until the program goes on.
    pub tool_change_s: Option<Param>,
    /// Seconds from M3/M4 (a start or a change of direction) until the program goes on.
    pub spindle_start_s: Option<Param>,
}

impl Motion {
    /// Every value that is set, with its name.
    pub fn named(&self) -> Vec<(String, &Param)> {
        let mut out = Vec::new();
        for (group, axes) in [("rapid", &self.rapid), ("accel", &self.accel)] {
            for (i, a) in ['x', 'y', 'z'].iter().enumerate() {
                if let Some(p) = axes.get(i) {
                    out.push((format!("{group}.{a}"), p));
                }
            }
        }
        for (name, p) in [
            ("tool_change_s", &self.tool_change_s),
            ("spindle_start_s", &self.spindle_start_s),
        ] {
            if let Some(p) = p {
                out.push((name.to_string(), p));
            }
        }
        out
    }

    fn check(&self) -> Result<(), String> {
        for (name, p) in self.named() {
            let bad = |why: &str| Err(format!("machine file: motion.{name}: {why}"));
            if p.source.trim().is_empty() {
                return bad("`source` is empty");
            }
            if p.basis.lacks_page(p.page) {
                return bad("a manual value needs its `page`");
            }
            let timed = name.ends_with("_s");
            if !p.value.is_finite() || p.value < 0.0 || (!timed && p.value == 0.0) {
                return bad("the value must be a number above zero (a time may be zero)");
            }
        }
        Ok(())
    }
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
    /// Highest cutting feed along the path, in `units` per minute.
    pub max_per_min: f64,
    /// Highest feed of one axis, in `units` per minute (a manual may give X, Y and Z
    /// apart). A missing axis has only the path limit.
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
}

impl Feed {
    /// The limit of axis 0 (X), 1 (Y) or 2 (Z), if the file gives one.
    pub fn axis(&self, axis: usize) -> Option<f64> {
        match axis {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => None,
        }
    }

    fn check(&self) -> Result<(), String> {
        let named = [
            ("max_per_min", Some(self.max_per_min)),
            ("x", self.x),
            ("y", self.y),
            ("z", self.z),
        ];
        for (name, v) in named {
            if let Some(v) = v
                && (!v.is_finite() || v <= 0.0)
            {
                return Err(format!(
                    "machine file: feed.{name}: the value must be a number above zero"
                ));
            }
        }
        Ok(())
    }
}

/// The machine values that a `[sources]` entry may name.
pub const SOURCED_VALUES: [&str; 11] = [
    "travel.x",
    "travel.y",
    "travel.z",
    "spindle.min_rpm",
    "spindle.max_rpm",
    "feed.max_per_min",
    "feed.x",
    "feed.y",
    "feed.z",
    "changer.pockets",
    "cycles.peck_clearance",
];

fn check_sources(m: &Machine) -> Result<(), String> {
    for (key, entry) in &m.sources {
        if !SOURCED_VALUES.contains(&key.as_str()) {
            return Err(format!(
                "machine file: sources: `{key}` is not a machine value (one of {})",
                SOURCED_VALUES.join(", ")
            ));
        }
        if entry.source.trim().is_empty() {
            return Err(format!("machine file: sources.{key}: the source is empty"));
        }
        if entry.basis.lacks_page(entry.page) {
            return Err(format!(
                "machine file: sources.{key}: a manual value needs its `page`"
            ));
        }
        let axis = key.strip_prefix("feed.").and_then(|a| match a {
            "x" => Some(0),
            "y" => Some(1),
            "z" => Some(2),
            _ => None,
        });
        if let Some(i) = axis
            && m.feed.axis(i).is_none()
        {
            return Err(format!(
                "machine file: sources.{key}: the file gives no such value"
            ));
        }
    }
    Ok(())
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
        match m.serial_prefix.as_deref() {
            None | Some("MF") | Some("ML") => {}
            Some(p) => {
                return Err(format!("machine file: serial_prefix `{p}` is not MF or ML"));
            }
        }
        m.feed.check()?;
        check_sources(&m)?;
        m.motion.check()?;
        if let Some(tool) = &m.collision {
            tool.check()?;
        }
        m.geometry.check(m.collision.as_ref())?;
        Ok(m)
    }

    /// The source, basis and page of the `[sources]` entry `key`. A value with no entry has
    /// the file's own source, and is not a manual fact.
    pub fn source_of(&self, key: &str) -> (&str, Basis, Option<u32>) {
        match self.sources.get(key) {
            Some(s) => (&s.source, s.basis, s.page),
            None => (&self.source, Basis::Calibration, None),
        }
    }

    /// `value` with its source, basis and page (`source_of`).
    pub fn sourced(&self, key: &str, value: f64) -> Param {
        let (source, basis, page) = self.source_of(key);
        Param {
            value,
            basis,
            source: source.to_string(),
            page,
        }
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
