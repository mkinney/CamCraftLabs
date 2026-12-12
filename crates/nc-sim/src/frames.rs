//! What each axis of an end point is measured from: work or machine coordinates.
//! Provenance: work offsets, G43, G53 and incremental distances as RS-274 (NIST RS274NGC,
//! public) defines them.

use nc_lint::token::Block;

use crate::execute::num;
use crate::interp::{AXES, Sim};
use crate::issue::Frame;
use crate::motion::plane_axes;

impl Sim<'_> {
    /// The frames of a canned cycle: an axis is in work coordinates when its start point
    /// is in the same ones; else the levels of the cycle cannot be compared with the
    /// start, so nothing is known. An axis that was lost before the cycle keeps that reason.
    pub(crate) fn cycle_frame(&self) -> [Frame; 3] {
        [0, 1, 2].map(|i| {
            let work = self.work_frame(i);
            match self.st.frame[i] {
                Frame::Unknown => Frame::Unknown,
                f if f == work => work,
                _ => Frame::CycleStart,
            }
        })
    }

    /// Work coordinates of one axis. Tool length compensation is along Z only.
    fn work_frame(&self, axis: usize) -> Frame {
        Frame::Work {
            wcs: self.st.wcs,
            tlo: axis == 2 && self.st.tlo,
        }
    }

    /// Which axes cutter compensation holds away from the end point of `b`. While it is on,
    /// those of its plane. After G40 an axis is back on the path when a block gives its
    /// position; an incremental word does not say where it counts from.
    pub(crate) fn set_beside(&mut self, b: &Block, machine_coords: bool) {
        self.st.next_beside = self.st.beside;
        let (first, second, ..) = plane_axes(self.st.plane);
        for (i, a) in AXES.iter().take(3).enumerate() {
            if self.st.comp {
                self.st.next_beside[i] |= i == first || i == second;
            } else if b.has(*a) && (self.st.absolute || machine_coords) {
                self.st.next_beside[i] = false;
            }
        }
    }

    /// The end point of `b`; also sets what each axis of it is measured from.
    pub(crate) fn target(&mut self, b: &Block, machine_coords: bool) -> [f64; 6] {
        self.set_beside(b, machine_coords);
        let mut t = self.st.pos;
        self.st.next_frame = self.st.frame;
        for (i, a) in AXES.iter().enumerate() {
            if let Some(v) = num(b, *a) {
                t[i] = if self.st.absolute || machine_coords {
                    v
                } else {
                    t[i] + v
                };
                // An incremental word keeps what its axis is measured from.
                if i < 3 && machine_coords {
                    self.st.next_frame[i] = Frame::Machine;
                } else if i < 3 && self.st.absolute {
                    self.st.next_frame[i] = self.work_frame(i);
                }
            }
        }
        t
    }
}
