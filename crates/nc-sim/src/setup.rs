//! The setup of one job, which no program and no machine file gives: where the work zero
//! is on the machine, and the tool in the spindle. With it, the path is placed in machine
//! coordinates for the collision check. Provenance: our own code; work offset, tool
//! length offset and machine coordinates as RS-274 (NIST RS274NGC, public) defines them.

use crate::geometry::{CollisionTool, GeometryFrame};
use crate::issue::{Frame, Move};
use crate::machine::{Basis, Machine};

/// What the operator gives for one job. Everything is optional: a value that is missing
/// makes the check that needs it "not simulated".
#[derive(Debug, Clone, Default)]
pub struct Setup {
    /// Machine coordinates of the program's X0 Y0 Z0 (the G54 values that the control
    /// shows, with tool length offsets measured from the spindle nose), in the machine
    /// file's units.
    pub work_offset: Option<[f64; 3]>,
    /// The tool and holder of the job; it goes before the machine file's envelope.
    pub tool: Option<CollisionTool>,
}

fn numbers(option: &str, text: &str, counts: &[usize]) -> Result<Vec<f64>, String> {
    let values: Vec<f64> = text
        .split(',')
        .map(|v| v.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect::<Option<_>>()
        .ok_or(format!("{option} {text}: numbers with commas between them"))?;
    if !counts.contains(&values.len()) {
        return Err(format!("{option} {text}: {} numbers", values.len()));
    }
    Ok(values)
}

impl Setup {
    /// Reads `--work-offset X,Y,Z` and `--tool-envelope D,LENGTH[,HOLDER_D,HOLDER_LENGTH]`.
    pub fn from_args(work: Option<&str>, tool: Option<&str>) -> Result<Setup, String> {
        let work_offset = match work {
            Some(w) => {
                let v = numbers("--work-offset", w, &[3])?;
                Some([v[0], v[1], v[2]])
            }
            None => None,
        };
        let tool = match tool {
            Some(t) => {
                let v = numbers("--tool-envelope", t, &[2, 4])?;
                let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
                let tool = CollisionTool {
                    source: "the tool of the job, given with --tool-envelope".to_string(),
                    basis: Basis::Calibration,
                    page: None,
                    diameter: at(0),
                    length: at(1),
                    holder_diameter: at(2),
                    holder_length: at(3),
                };
                tool.check()
                    .map_err(|e| e.replace("machine file: collision", "--tool-envelope"))?;
                Some(tool)
            }
            None => None,
        };
        Ok(Setup { work_offset, tool })
    }

    /// Checks the values against the machine file that they are used with.
    pub fn check(&self, machine: &Machine) -> Result<(), String> {
        if self.work_offset.is_some() && machine.geometry.frame == GeometryFrame::Program {
            return Err(
                "--work-offset: the geometry of this machine file is not in machine \
                 coordinates (geometry.frame), so the offset has no use"
                    .to_string(),
            );
        }
        match &self.tool {
            Some(tool) => machine.geometry.check(Some(tool)),
            None => Ok(()),
        }
    }
}

/// One move of the tool tip, in the frame and the units of the machine's geometry.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Placed {
    pub plane: i64,
    pub start: [f64; 3],
    pub end: [f64; 3],
    /// Arc centre and counter-clockwise flag.
    pub arc: Option<([f64; 3], bool)>,
}

/// A move as far as it can be placed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Place {
    /// Both ends are known.
    Whole(Placed),
    /// Not the whole move, with the reason. `end` is the end point when it is known,
    /// `lowest` the lowest Z of the tip when Z is known at both ends.
    Part {
        why: &'static str,
        end: Option<[f64; 3]>,
        lowest: Option<f64>,
    },
}

const NOT_SET: &str = "where an axis is on the machine is not known (program start, G28/G30, a tool change or a probing move), so the move to the next point is not checked";
const OTHER_OFFSET: &str =
    "a second work offset is in force, and --work-offset gives only the first";
const MIXED_ARC: &str = "an arc starts and ends in different coordinates";

/// Places the moves of one run for the collision check.
pub(crate) struct Placer<'a> {
    machine: &'a Machine,
    offset: [f64; 3],
    /// Height of the spindle nose above the tool tip.
    nose: f64,
    /// The work offset that `offset` stands for: the first one that the path uses.
    wcs: Option<(i64, i64)>,
}

impl<'a> Placer<'a> {
    pub fn new(machine: &'a Machine, offset: [f64; 3], tool: &CollisionTool) -> Placer<'a> {
        Placer {
            machine,
            offset,
            nose: tool.nose_above_tip(),
            wcs: None,
        }
    }

    /// What to add to a program coordinate to get the tool tip in the geometry's frame.
    fn shift(&mut self, axis: usize, frame: Frame) -> Result<f64, &'static str> {
        if self.machine.geometry.frame == GeometryFrame::Program {
            return Ok(0.0);
        }
        let below_nose = if axis == 2 { -self.nose } else { 0.0 };
        match frame {
            Frame::Unknown => Err(NOT_SET),
            Frame::Machine => Ok(below_nose),
            Frame::Work { wcs, tlo } => {
                if *self.wcs.get_or_insert(wcs) != wcs {
                    return Err(OTHER_OFFSET);
                }
                Ok(self.offset[axis] + if tlo { 0.0 } else { below_nose })
            }
        }
    }

    pub fn place(&mut self, m: &Move) -> Place {
        let k = self.machine.to_program(m.inch);
        let mut why = None;
        let mut ends = [[None; 3]; 2];
        let mut shifts = [[0.0; 3]; 2];
        for (e, (point, frames)) in [(m.start, m.start_frame), (m.end, m.end_frame)]
            .into_iter()
            .enumerate()
        {
            for i in 0..3 {
                match self.shift(i, frames[i]) {
                    Ok(s) => {
                        shifts[e][i] = s;
                        ends[e][i] = Some(point[i] / k + s);
                    }
                    Err(r) => why = why.or(Some(r)),
                }
            }
        }
        if m.arc.is_some() && shifts[0] != shifts[1] {
            why = why.or(Some(MIXED_ARC));
        }
        let known = |p: [Option<f64>; 3]| match p {
            [Some(x), Some(y), Some(z)] => Some([x, y, z]),
            _ => None,
        };
        match (known(ends[0]), known(ends[1]), why) {
            (Some(start), Some(end), None) => Place::Whole(Placed {
                plane: m.plane,
                start,
                end,
                arc: m.arc.map(|(c, ccw)| {
                    let s = shifts[0];
                    ([c[0] / k + s[0], c[1] / k + s[1], c[2] / k + s[2]], ccw)
                }),
            }),
            (_, end, why) => Place::Part {
                why: why.unwrap_or(NOT_SET),
                end,
                // A G18 or G19 arc can go below both of its ends.
                lowest: match (ends[0][2], ends[1][2]) {
                    (Some(a), Some(b)) if m.arc.is_none() || m.plane == 170 => Some(a.min(b)),
                    _ => None,
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Setup;

    #[test]
    fn the_job_values_are_read_and_bad_ones_refused() {
        let s = Setup::from_args(Some("7, -3.75,-8"), Some("0.25,1.5,1.8,2")).expect("setup");
        assert_eq!(s.work_offset, Some([7.0, -3.75, -8.0]));
        let t = s.tool.expect("tool");
        assert_eq!([t.diameter, t.length], [0.25, 1.5]);
        assert_eq!(t.nose_above_tip(), 3.5);
        let bare = Setup::from_args(None, Some("0.25,1.5")).expect("no holder");
        assert_eq!(bare.tool.map(|t| t.holder_diameter), Some(0.0));

        for bad in ["1,2", "1,2,x", "", "1,2,3,4", "1,2,inf"] {
            let e = Setup::from_args(Some(bad), None).expect_err(bad);
            assert!(e.contains("--work-offset"), "{e}");
        }
        for bad in ["0.25", "0,1", "0.25,1,2", "0.25,1,2,0", "-1,1"] {
            let e = Setup::from_args(None, Some(bad)).expect_err(bad);
            assert!(e.contains("--tool-envelope"), "{e}");
        }
    }
}
