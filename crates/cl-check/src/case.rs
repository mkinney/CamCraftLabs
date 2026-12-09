//! Cases and tolerances, read from TOML data (pilot/clcheck/cases.toml).
//! Tool shapes follow the usual 3-axis cutter classes of the CAM literature
//! (flat, ball, bull: a cylinder with a corner radius).

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseFile {
    pub tolerance: Tolerances,
    pub harness: Harness,
    pub case: Vec<Case>,
}

/// All tolerances in mm, except `axis_degrees`, which is in degrees.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerances {
    /// Path tip below the drop-cutter Z by more than this: a gouge.
    pub gouge: f64,
    /// Stock kept (largest grow of the tool that the tip stays on) less than
    /// the operation's stock to leave by more than this: stock to leave not kept.
    pub stock_to_leave: f64,
    /// Number of equal grow steps between 0 and an operation's stock to
    /// leave (one drop-cutter query per step and sample).
    pub stock_to_leave_levels: u32,
    /// Largest distance between samples along a feed move.
    pub sample_step: f64,
    /// Cut stock inside the part by more than this: a simulated gouge.
    pub sim_gouge: f64,
    /// Cut stock outside the part by more than the case's stock to leave plus
    /// this (and above the reachable envelope plus this): leftover.
    pub leftover: f64,
    /// CAMotics resolution (voxel size).
    pub sim_resolution: f64,
    /// Grid step and XY dilation radius of the reachable envelope.
    pub envelope_grid: f64,
    pub envelope_dilate: f64,
    /// Findings closer than this in XY form one region.
    pub cluster: f64,
    /// A posted tool axis may differ from the CL axis of its operation by no
    /// more than this many degrees.
    pub axis_degrees: f64,
}

/// Where the external programs run.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Harness {
    pub ocl_container: String,
    pub cam_container: String,
    /// The CamCraft checkout inside the containers.
    pub camcraft_dir: String,
    /// Scratch directory inside the containers (on the shared volume).
    pub work_dir: String,
    pub py_dir: String,
}

/// An operator's harness on its own: a TOML document with one `[harness]`
/// table, the shape of a case file's harness section. The audit server
/// reads it at start (`--harness`), so the containers and the paths inside
/// them come from the operator, not from a case file a model may write.
#[derive(Debug, Deserialize)]
struct HarnessFile {
    harness: Harness,
}

impl Harness {
    /// Reads the `[harness]` table of `text`.
    pub fn parse(text: &str) -> Result<Harness, String> {
        let f: HarnessFile = toml::from_str(text).map_err(|e| format!("harness file: {e}"))?;
        Ok(f.harness)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// Paths relative to the CamCraft checkout.
    pub nc: String,
    pub mesh: String,
    #[serde(default)]
    pub camproj: Option<String>,
    pub stock_min: [f64; 3],
    pub stock_max: [f64; 3],
    /// The stock that the case means to leave on the part at the end.
    pub stock_to_leave: f64,
    /// Indexed tilt-head 3+2 work: the rotary axes are read from the
    /// machine in `camproj`, and each tool axis gets its own 3-axis check
    /// in the tool frame. CAMotics is 3-axis, so there is no simulation.
    #[serde(default)]
    pub indexed: bool,
    /// For an indexed case on a part-turning 4th axis (CamCraftLabs#129):
    /// the frame of the program's X Y Z. Only `false` (machine positions,
    /// the part turns about `table_pivot`) is verified; it must be stated.
    #[serde(default)]
    pub rtcp: Option<bool>,
    /// The program point on the part-turning axis (the post's work offset
    /// on the rotary centre line), in mm.
    #[serde(default)]
    pub table_pivot: Option<[f64; 3]>,
    pub op: Vec<Op>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Op {
    pub name: String,
    /// CamCraft tool name (CL data) and NC tool number.
    pub tool: String,
    pub tool_number: u32,
    pub shape: Shape,
    pub diameter: f64,
    #[serde(default)]
    pub corner_r: f64,
    #[serde(default)]
    pub stock_to_leave: f64,
    /// The operation's own path tolerance (chordal deviation it may make);
    /// a tip below the surface by no more than this is not a gouge finding.
    #[serde(default)]
    pub tolerance: f64,
    /// The lowest tip Z the operation may cut to.
    pub floor_z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Flat,
    Ball,
    Bull,
}

impl Op {
    /// Corner radius as used by the cutter model (a ball's is its radius).
    pub fn corner(&self) -> f64 {
        match self.shape {
            Shape::Flat => 0.0,
            Shape::Ball => self.diameter / 2.0,
            Shape::Bull => self.corner_r,
        }
    }

    /// `shape:diameter:corner_r` of the cutter, grown by `grow` all round.
    pub fn cutter_spec(&self, grow: f64) -> String {
        let r = self.corner() + grow;
        let shape = match (self.shape, r > 0.0) {
            (Shape::Ball, _) => "ball",
            (_, false) => "flat",
            (_, true) => "bull",
        };
        format!("{shape}:{}:{}", self.diameter + 2.0 * grow, r)
    }
}

impl CaseFile {
    pub fn parse(text: &str) -> Result<CaseFile, String> {
        let f: CaseFile = toml::from_str(text).map_err(|e| format!("cases file: {e}"))?;
        for c in &f.case {
            if c.op.is_empty() {
                return Err(format!("case {}: no operation", c.name));
            }
            if c.indexed && c.camproj.is_none() {
                return Err(format!("case {}: indexed needs a camproj", c.name));
            }
            match (c.table_pivot, c.rtcp) {
                (None, None) => {}
                (Some(p), Some(false)) if c.indexed && p.iter().all(|v| v.is_finite()) => {}
                _ => {
                    return Err(format!(
                        "case {}: a part-turning axis needs indexed = true, a finite table_pivot and rtcp = false (the only verified frame), stated together",
                        c.name
                    ));
                }
            }
            for o in &c.op {
                if o.diameter <= 0.0 || o.corner() < 0.0 || o.corner() > o.diameter / 2.0 + 1e-9 {
                    return Err(format!("case {}: op {}: bad tool geometry", c.name, o.name));
                }
            }
        }
        let t = &f.tolerance;
        if t.sample_step <= 0.0
            || t.envelope_grid <= 0.0
            || t.cluster <= 0.0
            || t.axis_degrees <= 0.0
            || t.axis_degrees > 90.0
        {
            return Err(
                "tolerance: sample_step, envelope_grid and cluster must be > 0, and axis_degrees must be in (0, 90]"
                    .into(),
            );
        }
        Ok(f)
    }
}

impl Case {
    pub fn op_names(&self) -> Vec<String> {
        self.op.iter().map(|o| o.name.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: &str = include_str!("../../../pilot/clcheck/cases.toml");
    const SEEDED: &str = include_str!("../../../pilot/clcheck/seeded.toml");

    #[test]
    fn the_committed_case_files_parse() {
        for text in [CASES, SEEDED] {
            let f = CaseFile::parse(text).expect("parses");
            assert!(!f.case.is_empty());
        }
    }

    #[test]
    fn cutter_specs_grow_the_tool() {
        let mut o = Op {
            name: "o".into(),
            tool: "t".into(),
            tool_number: 1,
            shape: Shape::Flat,
            diameter: 6.0,
            corner_r: 0.0,
            stock_to_leave: 0.0,
            tolerance: 0.0,
            floor_z: 0.0,
        };
        assert_eq!(o.cutter_spec(0.0), "flat:6:0");
        assert_eq!(o.cutter_spec(0.5), "bull:7:0.5");
        o.shape = Shape::Ball;
        assert_eq!(o.cutter_spec(0.5), "ball:7:3.5");
        o.shape = Shape::Bull;
        o.corner_r = 1.0;
        assert_eq!(o.cutter_spec(0.0), "bull:6:1");
    }

    #[test]
    fn bad_data_is_refused() {
        let bad = [
            CASES.replace("diameter = 12.0", "diameter = -1.0"),
            CASES.replace("gouge = 0.01", "gouge = 0.01\nbogus = 1"),
            CASES.replace("sample_step = 0.25", "sample_step = 0.0"),
            // A part-turning axis states its frame completely, and only the
            // verified one (CamCraftLabs#129).
            CASES.replace("rtcp = false\n", ""),
            CASES.replace("rtcp = false", "rtcp = true"),
            CASES.replace("table_pivot = [0.0, 0.0, 0.0]\n", ""),
        ];
        for b in bad {
            assert!(CaseFile::parse(&b).is_err());
        }
    }
}
