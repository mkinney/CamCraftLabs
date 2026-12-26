//! Which end mill of the Make it page cuts which place (CamCraftLabs#1412): the first one cuts each
//! floor where it fits, the last one only the narrow places. A small inside corner of the outline is
//! cut with the last one too, or the page says that metal stays there.
//! When it is not sure that the first one fits, the last one cuts the place.
//! Provenance: our own rule on the floors, their widths and the inside corners.

use super::features::Features;
use super::route::{ALIGN, Clamp, Kind};
use super::steps::BELOW;
use super::tools::fits;
use crate::access::Access;
use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{V, dot};
use crate::walls::Floor;

/// Levels within this are the same, mm.
const SAME: f64 = 0.01;
/// A floor of which a tool from above reaches less than this share is not sure to be wide.
const REACHED: f64 = 0.98;

/// What each end mill cuts in one clamping, as depths under the top, mm.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Share {
    /// The deepest floor where the first end mill fits.
    pub wide: Option<f64>,
    /// The deepest floor or corner for the last one.
    pub tight: Option<f64>,
    /// The small corners of the outline, which the last one cuts.
    pub corners: Option<f64>,
    /// The smallest radius of the corners of the outline that no end mill here can cut.
    pub stay: Option<f64>,
}

/// An inside corner that the first end mill does not fit.
struct Corner {
    radius: f64,
    /// Its lower end under the top, mm.
    deep: f64,
}

impl Corner {
    /// It stands on something `deep` under the top; a round at its foot can end it a little higher.
    fn stands_on(&self, deep: f64) -> bool {
        (self.deep - SAME..=self.deep + 2.0 * self.radius + SAME).contains(&deep)
    }
}

/// The part, and what is known of its floors.
pub struct Part<'a> {
    pub brep: &'a Brep,
    pub floors: &'a [Floor],
    pub acc: &'a Access,
    /// The directions of `acc`.
    pub directions: &'a [V],
}

impl Part<'_> {
    /// An end mill of `d` inches along `up` fits everywhere on the floor `face`. A floor with a wall
    /// on one side only has no width.
    fn is_wide(&self, face: usize, up: V, d: f64) -> bool {
        let k = self.directions.iter().position(|x| dot(*x, up) > ALIGN);
        let seen = k.is_some_and(|k| self.acc.face_reach(face, k) >= REACHED);
        let mut own = self.floors.iter().filter(|f| f.face == face);
        seen && own.all(|f| fits(d, f.least))
    }

    /// The least and the greatest level of `faces` along `d`.
    fn levels(&self, faces: impl Iterator<Item = usize>, d: V) -> (f64, f64) {
        let points = faces.filter_map(|f| self.brep.faces.get(f));
        let levels = points.flat_map(|f| &f.vertices).map(|v| dot(*v, d));
        levels.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
    }
}

/// Fills in the share of each clamping, for the end mills `mills`, which cut at most `most` times
/// their size deep.
pub fn share(all: &mut [Features], clamps: &[Clamp], part: &Part, mills: &[f64], most: f64) {
    let (Some(first), Some(last)) = (mills.first(), mills.last()) else {
        return;
    };
    let groups = cyl::groups(part.brep);
    for (f, c) in all.iter_mut().zip(clamps) {
        let up = c.setup.direction;
        let (low, high) = part.levels(0..part.brep.faces.len(), up);
        let small = |g: &&CylGroup| {
            let own = g.faces.iter().any(|x| c.setup.faces.contains(x));
            let along = dot(g.axis, up).abs() > ALIGN;
            // The corners of an opening are cut with it.
            let window = g.faces.iter().any(|x| f.windows.contains(x));
            !g.is_hole() && own && along && !window && !fits(*first, 2.0 * g.radius)
        };
        let corners = groups.iter().filter(small).map(|g| Corner {
            radius: g.radius,
            deep: high - part.levels(g.faces.iter().copied(), up).0,
        });
        let corners: Vec<Corner> = corners.collect();
        let wide = |(face, deep): &(usize, f64)| {
            part.is_wide(*face, up, *first) && !corners.iter().any(|x| x.stands_on(*deep))
        };
        let (wide, tight): (Vec<_>, Vec<_>) = f.floors.iter().copied().partition(wide);
        let deepest = |x: Vec<(usize, f64)>| x.into_iter().map(|(_, deep)| deep).reduce(f64::max);
        let mut out = Share {
            wide: deepest(wide),
            tight: deepest(tight),
            ..Share::default()
        };
        let on_floor = |x: &&Corner| f.floors.iter().any(|(_, deep)| x.stands_on(*deep));
        let (_, free): (Vec<&Corner>, Vec<&Corner>) = corners.iter().partition(on_floor);
        let to_end = |x: &&Corner| c.kind == Kind::First && x.stands_on(high - low);
        let (outline, between): (Vec<&Corner>, Vec<&Corner>) = free.into_iter().partition(to_end);
        // One that ends on something else, and no deeper than the floors.
        for x in between {
            if f.pocket.is_some_and(|deep| x.deep <= deep) {
                out.tight = Some(out.tight.map_or(x.deep, |t: f64| t.max(x.deep)));
            }
        }
        if let Some(r) = outline.iter().map(|x| x.radius).reduce(f64::min) {
            let deep = high - low + BELOW;
            if deep <= most * last * 25.4 + 1e-6 {
                out.corners = Some(deep);
            } else {
                out.stay = Some(r);
            }
        }
        f.share = out;
    }
}
