//! How deep each end mill of the Make it page must reach (CamCraftLabs#1350): the first one goes down
//! the outline and into the places where it fits, the last one into the openings and the narrow
//! places (CamCraftLabs#1412), so each has a depth of its own to be checked and printed.
//! Provenance: our own rule; the limit is the depth ratio of the settings.

use super::Line;
use super::features::Features;
use super::route::{Clamp, Kind};
use super::steps::BELOW;
use super::tools::{Tool, fits};
use crate::text::{f0, tr};

/// The deepest cut of each end mill, mm.
#[derive(Debug, Clone, Copy)]
pub struct Far {
    pub outline: f64,
    /// Of the floors and the milled holes where the first one fits; 0 without any.
    pub wide: f64,
    /// Of the openings and all narrow places; 0 without any.
    pub inside: f64,
}

impl Far {
    /// For a part that stands `tall` in the first clamping and is cut with `mills`.
    pub fn of(clamps: &[Clamp], all: &[Features], tall: f64, mills: &[f64]) -> Far {
        let mut far = Far {
            outline: tall + BELOW,
            wide: 0.0,
            inside: 0.0,
        };
        for (c, f) in clamps.iter().zip(all) {
            for h in f.holes.iter().filter(|h| h.milled) {
                let deep = h.end + h.below(c.kind == Kind::First);
                if mills.first().is_some_and(|d| fits(*d, h.diameter)) {
                    far.wide = far.wide.max(deep);
                } else {
                    far.inside = far.inside.max(deep);
                }
            }
            far.wide = far.wide.max(f.share.wide.unwrap_or(0.0));
            let open = f.opening.then_some(far.outline);
            let narrow = [f.share.tight, f.share.corners, open].into_iter();
            far.inside = narrow.flatten().fold(far.inside, f64::max);
        }
        far
    }

    /// How deep `tool` must reach, when `mills` are the end mills of the part.
    pub fn reach(&self, tool: &Tool, mills: &[f64]) -> f64 {
        let first = self.outline.max(self.wide);
        match (tool, mills) {
            (Tool::Mill(d), [_, .., last]) if d == last => self.inside,
            (Tool::Mill(_), [_, _, ..]) => first,
            _ => first.max(self.inside),
        }
    }

    /// What to say when an end mill would have to cut deeper than `most` times its size; none when
    /// each one reaches.
    pub fn stops(&self, mills: &[f64], most: f64) -> Option<Line> {
        // One end mill alone is the thickest that gets in everywhere.
        let wide = match mills {
            [_] => "worksheet.too_far.inside",
            _ => "worksheet.too_far",
        };
        let cuts = [
            (mills.first(), self.outline, "worksheet.too_far"),
            (mills.first(), self.wide, wide),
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
