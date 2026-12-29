//! The types of `mold make` (CamCraftLabs#234): its settings, the cuts and the plan of the mold.
//! Provenance: our own code.

use crate::check::Check;
use crate::make_feed::{Pin, Sprue};
use crate::make_gate::{GateKind, GateSizes};
use crate::settings::Settings;
use crate::shape::Shape;
use findings::{Finding, Report};
use machinability::geom::V;
use serde::Serialize;

/// The settings of `mold make`: the part check's settings (pull, parting plane, material) and
/// the machine, the shrinkage and the body name of the part in SolidCraft.
#[derive(Debug, Clone)]
pub struct MakeSettings {
    pub check: Settings,
    /// A process id of data/mold/processes.json: `injection`, `epoxy-tooling` (the same mold
    /// cast in epoxy, CamCraftLabs#236), a silicone process (`resin-silicone`,
    /// `pewter-silicone`), whose mold is made by `silicone::make`, or a gravity process of
    /// `cast::MAKE` (CamCraftLabs#235), which `check.process` names too.
    pub process: String,
    /// The mold material (an epoxy or a silicone of materials.json); None: the first of the
    /// process row's `mold_materials` that the material can go into.
    pub mold_material: Option<String>,
    /// An injection machine of data/mold/machines.json (not used by a silicone or gravity mold).
    pub machine: String,
    /// The crucible to check a gravity pour against: a row of data/mold/crucibles.json, or
    /// its volume in cm3 (CAST-MELT). At most one.
    pub crucible: Option<String>,
    pub crucible_cm3: Option<f64>,
    /// Put the part check's offered draft (`solid.draft` steps) in front of the mold.
    pub add_draft: bool,
    /// Shrinkage in per cent; None: the middle of the material's range.
    pub shrink_pct: Option<f64>,
    /// The name SolidCraft gives the part's body when the part is opened with `--in`.
    pub part_body: String,
    /// The user's gate place (CamCraftLabs#578); None: chosen from the part.
    pub gate_at: Option<crate::gate_place::GateChoice>,
    /// Faces marked cosmetic, by id: no gate goes on them (CamCraftLabs#578).
    pub cosmetic_faces: Vec<usize>,
    /// The gate type of an injection mold (CamCraftLabs#577); the edge gate by default. A
    /// gravity or silicone mold takes only the default.
    pub gate: GateKind,
    /// The number of cavities of an injection mold: 1, 2 or 4 (CamCraftLabs#579).
    pub cavities: u32,
    /// The one-piece open mold of a silicone mold (CamCraftLabs#966): a cylinder of silicone
    /// open at the part's flat base, its cores joined past the other end, with no split, spout,
    /// gate, vents or keys. Only a silicone process takes it.
    pub open_mold: bool,
}

/// One solid cut from the block: what it is, the rule that sizes it, and the solid. `start` is
/// the 1 mm disc that a tapered solid is extruded from (it is cut too).
#[derive(Debug, Clone, Serialize)]
pub struct Cut {
    pub piece: String,
    pub rule: String,
    pub shape: Shape,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Shape>,
}

/// The mold, in the part's frame (mm): the block, the scaling of the part and every cut.
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub part: String,
    pub part_body: String,
    /// injection, epoxy-tooling, or a casting process of `cast::MAKE`.
    pub process: String,
    /// The epoxy of an epoxy tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mold_material: Option<String>,
    /// The injection machine; empty for a gravity mold.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub machine: String,
    pub material: String,
    /// The whole shrinkage the cavity is scaled by: the plastic's, plus the epoxy's cure
    /// shrinkage for an epoxy tool (MOLD-SHRINK).
    pub shrink_pct: f64,
    /// The scale factor 1 + shrinkage, about `origin`.
    pub factor: f64,
    pub origin: V,
    pub parting: f64,
    pub block_min: V,
    pub block_max: V,
    pub sprue: Sprue,
    pub runner_mm: f64,
    /// A trapezoid or half-round runner in one half (CamCraftLabs#580), sized for the flow of
    /// the full-round `runner_mm`; None: the full-round runner in both halves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner: Option<crate::make_runner_shape::RunnerSection>,
    /// Gate depth, width and land, mm: of the edge gate, the fan's land, or the gate into the
    /// tab; for a tunnel gate the orifice diameter twice and no land, for a pin gate the same
    /// with its land.
    pub gate: [f64; 3],
    /// Where the gate is and why (CamCraftLabs#578); None for a gravity mold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_place: Option<crate::gate_place::GatePlace>,
    /// The gate type of an injection mold and its sizes (CamCraftLabs#577); None for a gravity
    /// mold, whose ingates are in `cast`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_type: Option<GateKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_sizes: Option<GateSizes>,
    /// The runner plane, the pin gate's place and the opening strokes of a three-plate mold
    /// (CamCraftLabs#608); None for a two-plate mold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_plate: Option<crate::make_three_plate::ThreePlate>,
    pub pins: Vec<Pin>,
    pub dowel_mm: f64,
    pub cuts: Vec<Cut>,
    /// Sprue, runner, well and gate: the feed system of one shot.
    pub feed_volume_mm3: f64,
    pub notes: Vec<String>,
    /// The gravity feed system (CamCraftLabs#235); None for an injection mold.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast: Option<crate::cast_layout::CastPlan>,
    /// The cavities and the balanced runner of a mold with two or four cavities
    /// (CamCraftLabs#579); None for one cavity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<crate::make_runner::Layout>,
}

/// The plan, its findings (the part check, then shot, clamp, flow and size) and the part check.
#[derive(Debug, Clone, Serialize)]
pub struct Made {
    pub plan: Plan,
    pub report: Report,
    #[serde(skip)]
    pub check: Check,
    /// The shot is below the machine's range (`fit::Fit::shot_under`): MOLD-SHOT refuses in both
    /// directions, and the way out is another one (CamCraftLabs#1546).
    #[serde(skip)]
    pub shot_under: bool,
}

impl Made {
    pub(crate) fn new(plan: Plan, all: Vec<Finding>, check: Check, shot_under: bool) -> Made {
        let report = Report::new(all);
        Made {
            plan,
            report,
            check,
            shot_under,
        }
    }
}

/// A length rounded to 0.1 micrometre.
pub fn r4(x: f64) -> f64 {
    let r = (x * 1e4).round() / 1e4;
    if r == 0.0 { 0.0 } else { r }
}

/// A point rounded to 0.1 micrometre, so that the plan and the script give the same numbers.
pub fn r4v(p: V) -> V {
    p.map(r4)
}
