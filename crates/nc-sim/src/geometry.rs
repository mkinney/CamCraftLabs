//! Machine geometry of the machine file: axis-aligned solids, what each one moves with,
//! and the tool and holder envelope. Provenance: our own TOML format (CamCraftLabs#121);
//! the values and their sources come from each machine file.

use serde::Deserialize;

use crate::machine::Basis;

/// Touching is not a collision; this is only rounding room.
pub const EPSILON: f64 = 1e-9;

/// What a solid is fixed to while the program runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Carrier {
    /// Fixed in the frame of the geometry: the solid rides on the table (or the table
    /// does not move). The bounds are positions in that frame.
    #[default]
    Table,
    /// Fixed to the spindle in X, Y and Z (a spindle head). X and Y are measured from
    /// the spindle axis, Z from the spindle nose (the top of the holder envelope).
    Spindle,
    /// Fixed to the spindle in X and Y only: the column or enclosure of a machine whose
    /// table carries X and Y. X and Y are measured from the spindle axis; Z is a
    /// position in the frame of the geometry.
    SpindleXy,
}

impl Carrier {
    pub fn word(self) -> &'static str {
        match self {
            Carrier::Table => "table",
            Carrier::Spindle => "spindle",
            Carrier::SpindleXy => "spindle_xy",
        }
    }
}

/// What the positions of the solids are measured from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryFrame {
    /// The program's own coordinates, with every work offset zero.
    #[default]
    Program,
    /// Machine coordinates: the X, Y and Z that G53 takes, with Z at the spindle nose.
    /// The check then needs the work offset of the job ([`crate::Setup`]).
    Machine,
}

impl GeometryFrame {
    pub fn word(self) -> &'static str {
        match self {
            GeometryFrame::Program => "program",
            GeometryFrame::Machine => "machine",
        }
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
    /// What the solid moves with; `table` when not given.
    #[serde(default)]
    pub moves_with: Carrier,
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

    /// Squared horizontal distance from the point (x, y) to the box's footprint.
    pub fn xy_distance_sq(&self, x: f64, y: f64) -> f64 {
        let dx = (self.x_min - x).max(0.0).max(x - self.x_max);
        let dy = (self.y_min - y).max(0.0).max(y - self.y_max);
        dx * dx + dy * dy
    }
}

/// The table, column, spindle head and enclosure of one machine. Every solid is
/// optional; a missing one leaves the check "not simulated" for that solid, and the
/// solids that are there are still checked.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    #[serde(default)]
    pub frame: GeometryFrame,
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

    /// Checks each solid, and that no solid fixed to the spindle always overlaps the
    /// tool and holder envelope (that is a wrong machine file, not a program fault).
    pub fn check(&self, tool: Option<&CollisionTool>) -> Result<(), String> {
        for (name, solid) in self.named() {
            solid.check(name)?;
        }
        let Some(tool) = tool else {
            return Ok(());
        };
        for (name, solid) in self.named() {
            let inside = match solid.moves_with {
                Carrier::Table => false,
                Carrier::Spindle => tool.pieces_from_nose().iter().any(|&(r, lo, hi)| {
                    r > 0.0
                        && solid.xy_distance_sq(0.0, 0.0) < r * r - EPSILON
                        && hi.min(solid.z_max) - lo.max(solid.z_min) > EPSILON
                }),
                Carrier::SpindleXy => {
                    let r = tool.diameter.max(tool.holder_diameter) / 2.0;
                    solid.xy_distance_sq(0.0, 0.0) < r * r - EPSILON
                }
            };
            if inside {
                return Err(format!(
                    "machine file: geometry.{name} moves with the spindle ({}) and overlaps \
                     the tool and holder envelope of [collision] at every position",
                    solid.moves_with.word()
                ));
            }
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
    pub fn check(&self) -> Result<(), String> {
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

    /// Height of the spindle nose above the tool tip: the top of the holder envelope.
    pub fn nose_above_tip(&self) -> f64 {
        self.length + self.holder_length
    }

    /// The tool and holder cylinders as (radius, bottom, top), Z measured from the
    /// spindle nose (so both are at or below zero).
    pub fn pieces_from_nose(&self) -> [(f64, f64, f64); 2] {
        let nose = self.nose_above_tip();
        [
            (self.diameter / 2.0, -nose, self.length - nose),
            (self.holder_diameter / 2.0, self.length - nose, 0.0),
        ]
    }
}
