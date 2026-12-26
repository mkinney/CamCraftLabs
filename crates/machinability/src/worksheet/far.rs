//! How deep each end mill of the Make it page must reach (CamCraftLabs#1350): the first one goes down
//! the outline, the last one into the pockets, the openings and the milled holes, so each has a depth
//! of its own to be checked and printed.
//! Provenance: our own rule; the limit is the depth ratio of the settings.

use super::Line;
use super::features::Features;
use super::route::{Clamp, Kind};
use super::steps::BELOW;
use super::tools::Tool;
use crate::text::{f0, tr};

/// The deepest cut of each end mill, mm.
#[derive(Debug, Clone, Copy)]
pub struct Far {
    pub outline: f64,
    /// Of the pockets, the openings and the milled holes; 0 without any.
    pub inside: f64,
}

impl Far {
    /// For a part that stands `tall` in the first clamping.
    pub fn of(clamps: &[Clamp], all: &[Features], tall: f64) -> Far {
        let outline = tall + BELOW;
        let deep = clamps.iter().zip(all).flat_map(|(c, f)| {
            let first = c.kind == Kind::First;
            let holes = f.holes.iter().filter(|h| h.milled);
            let holes = holes.map(move |h| h.end + h.below(first));
            let open = f.opening.then_some(outline);
            holes.chain(f.pocket).chain(open)
        });
        Far {
            outline,
            inside: deep.fold(0.0, f64::max),
        }
    }

    /// How deep `tool` must reach, when `mills` are the end mills of the part.
    pub fn reach(&self, tool: &Tool, mills: &[f64]) -> f64 {
        match (tool, mills) {
            (Tool::Mill(d), [_, .., last]) if d == last => self.inside,
            (Tool::Mill(_), [_, _, ..]) => self.outline,
            _ => self.outline.max(self.inside),
        }
    }

    /// What to say when an end mill would have to cut deeper than `most` times its size; none when
    /// each one reaches.
    pub fn stops(&self, mills: &[f64], most: f64) -> Option<Line> {
        let cuts = [
            (mills.first(), self.outline, "worksheet.too_far"),
            (mills.last(), self.inside, "worksheet.too_far.inside"),
        ];
        let (d, reach, id) = cuts
            .into_iter()
            .filter_map(|(d, reach, id)| Some((*d?, reach, id)))
            .find(|(d, reach, _)| *reach > most * d * 25.4 + 1e-6)?;
        let text = tr!(id, reach = f0(reach.ceil()), tool = Tool::Mill(d).name());
        Some(Line::new(
            text,
            tr!("worksheet.too_far.why", most = f0(most)),
        ))
    }
}

#[cfg(test)]
#[path = "far_tests.rs"]
mod tests;
