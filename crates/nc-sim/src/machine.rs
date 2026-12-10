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
}

/// Where a motion value comes from.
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
            if p.basis == Basis::Manual && p.page.is_none() {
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

/// One axis-aligned machine solid, in the machine file's units.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Solid {
    pub source: String,
    pub basis: Basis,
    /// Page of the manual (required when `basis = "manual"`).
    pub page: Option<u32>,
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub z_min: f64,
    pub z_max: f64,
}

impl Solid {
    fn check(&self, name: &str) -> Result<(), String> {
        let bad = |why: &str| Err(format!("machine file: geometry.{name}: {why}"));
        if self.source.trim().is_empty() {
            return bad("`source` is empty");
        }
        if self.basis == Basis::Manual && self.page.is_none() {
            return bad("a manual value needs its `page`");
        }
        let values = [
            self.x_min, self.x_max, self.y_min, self.y_max, self.z_min, self.z_max,
        ];
        if !values.iter().all(|v| v.is_finite()) {
            return bad("the bounds must be finite numbers");
        }
        for (axis, (min, max)) in [
            ("x", (self.x_min, self.x_max)),
            ("y", (self.y_min, self.y_max)),
            ("z", (self.z_min, self.z_max)),
        ] {
            if max <= min {
                return bad(&format!("{axis}_max must be above {axis}_min"));
            }
        }
        Ok(())
    }

    /// Smallest extent of the box; the collision sampler keeps its step below half of it.
    pub fn min_extent(&self) -> f64 {
        (self.x_max - self.x_min)
            .min(self.y_max - self.y_min)
            .min(self.z_max - self.z_min)
    }
}

/// The table, column, spindle head and enclosure of one machine. Every solid is
/// optional, but a missing solid makes the collision check "not simulated".
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    #[serde(default)]
    pub table: Option<Solid>,
    #[serde(default)]
    pub column: Option<Solid>,
    #[serde(default)]
    pub head: Option<Solid>,
    #[serde(default)]
    pub enclosure: Option<Solid>,
}

impl Geometry {
    /// Every solid that is set, with its name.
    pub fn named(&self) -> Vec<(&'static str, &Solid)> {
        let mut out = Vec::new();
        for (name, solid) in [
            ("table", &self.table),
            ("column", &self.column),
            ("head", &self.head),
            ("enclosure", &self.enclosure),
        ] {
            if let Some(solid) = solid {
                out.push((name, solid));
            }
        }
        out
    }

    fn check(&self) -> Result<(), String> {
        for (name, solid) in self.named() {
            solid.check(name)?;
        }
        Ok(())
    }
}

/// The tool and holder envelope the collision check uses. The simulator does not read
/// a tool table, so this is one envelope for the machine file, with its own source.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollisionTool {
    pub source: String,
    pub basis: Basis,
    /// Page of the manual (required when `basis = "manual"`).
    pub page: Option<u32>,
    /// Diameter of the cutting part and shank, in `units`.
    pub diameter: f64,
    /// Length from the tool tip to the start of the holder, in `units`.
    pub length: f64,
    /// Diameter of the holder; zero means no holder.
    pub holder_diameter: f64,
    /// Length of the holder above the tool, in `units`.
    pub holder_length: f64,
}

impl CollisionTool {
    fn check(&self) -> Result<(), String> {
        let bad = |why: &str| Err(format!("machine file: collision: {why}"));
        if self.source.trim().is_empty() {
            return bad("`source` is empty");
        }
        if self.basis == Basis::Manual && self.page.is_none() {
            return bad("a manual value needs its `page`");
        }
        let values = [
            self.diameter,
            self.length,
            self.holder_diameter,
            self.holder_length,
        ];
        if !values.iter().all(|v| v.is_finite()) || self.diameter <= 0.0 || self.length <= 0.0 {
            return bad("diameter and length must be finite numbers above zero");
        }
        if (self.holder_diameter > 0.0) != (self.holder_length > 0.0) {
            return bad(
                "holder_diameter and holder_length must both be zero or both be above zero",
            );
        }
        if self.holder_diameter < 0.0 || self.holder_length < 0.0 {
            return bad("the holder values cannot be negative");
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
        m.motion.check()?;
        m.geometry.check()?;
        if let Some(tool) = &m.collision {
            tool.check()?;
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
