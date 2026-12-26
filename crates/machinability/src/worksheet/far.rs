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
mod tests {
    use super::*;

    const TWO: [f64; 2] = [0.25, 0.125];

    /// A part 20 mm high with a pocket 10 mm deep: 20.5 mm for the outline, 10 mm for the pocket.
    #[test]
    fn each_end_mill_has_its_own_depth() {
        let far = Far {
            outline: 20.5,
            inside: 10.0,
        };
        assert_eq!(far.reach(&Tool::Mill(0.25), &TWO), 20.5);
        assert_eq!(far.reach(&Tool::Mill(0.125), &TWO), 10.0);
        // One end mill does both.
        assert_eq!(far.reach(&Tool::Mill(0.25), &[0.25]), 20.5);
        let deep = Far {
            inside: 23.0,
            ..far
        };
        assert_eq!(deep.reach(&Tool::Mill(0.25), &[0.25]), 23.0);
    }

    /// Four times 3.175 mm is 12.7 mm, and four times 6.35 mm is 25.4 mm.
    #[test]
    fn the_small_end_mill_has_the_limit_of_its_own_size() {
        let far = |outline, inside| Far { outline, inside };
        assert!(far(20.5, 12.7).stops(&TWO, 4.0).is_none());
        let small = far(20.5, 15.0).stops(&TWO, 4.0).expect("too far");
        assert!(small.text.contains("1/8 in"), "{small:?}");
        assert!(small.text.contains("15 mm deep"), "{small:?}");
        assert!(far(20.5, 15.0).stops(&[0.25], 4.0).is_none());
        let high = far(30.5, 15.0).stops(&TWO, 4.0).expect("too far");
        assert!(high.text.contains("1/4 in"), "{high:?}");
        assert!(high.text.contains("too high for this page"), "{high:?}");
    }
}
